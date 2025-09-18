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
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:11"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:19"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:19"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:19"]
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
    #[c2rust::src_loc = "345:1"]
    pub type xmlElementPtr = *mut xmlElement;
    #[c2rust::src_loc = "344:1"]
    pub type xmlElement = _xmlElement;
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
    #[c2rust::src_loc = "252:1"]
    pub type xmlAttributePtr = *mut xmlAttribute;
    #[c2rust::src_loc = "251:1"]
    pub type xmlAttribute = _xmlAttribute;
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
    use super::parser_h::{_xmlParserCtxt, _xmlParserInput, _xmlSAXLocator};
    use super::xmlIO_h::_xmlParserInputBuffer;
    use super::xmlregexp_h::xmlRegexpPtr;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
        #[c2rust::src_loc = "680:11"]
        pub fn xmlBuildQName(
            ncname: *const xmlChar,
            prefix: *const xmlChar,
            memory: *mut xmlChar,
            len: std::ffi::c_int,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "685:11"]
        pub fn xmlSplitQName2(name: *const xmlChar, prefix: *mut *mut xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "688:11"]
        pub fn xmlSplitQName3(name: *const xmlChar, len: *mut std::ffi::c_int) -> *const xmlChar;
        #[c2rust::src_loc = "826:11"]
        pub fn xmlNewDocNode(
            doc: xmlDocPtr,
            ns: xmlNsPtr,
            name: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "913:11"]
        pub fn xmlGetLineNo(node: *const xmlNode) -> std::ffi::c_long;
        #[c2rust::src_loc = "919:11"]
        pub fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
        #[c2rust::src_loc = "925:11"]
        pub fn xmlIsBlankNode(node: *const xmlNode) -> std::ffi::c_int;
        #[c2rust::src_loc = "964:11"]
        pub fn xmlUnlinkNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "975:11"]
        pub fn xmlFreeNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "1049:11"]
        pub fn xmlNodeListGetString(
            doc: xmlDocPtr,
            list: *const xmlNode,
            inLine: std::ffi::c_int,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "1124:11"]
        pub fn xmlBufferWriteCHAR(buf: xmlBufferPtr, string: *const xmlChar);
        #[c2rust::src_loc = "1127:11"]
        pub fn xmlBufferWriteChar(buf: xmlBufferPtr, string: *const std::ffi::c_char);
        #[c2rust::src_loc = "1130:11"]
        pub fn xmlBufferWriteQuotedString(buf: xmlBufferPtr, string: *const xmlChar);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:19"]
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
    use super::iconv_h::iconv_t;
}
#[c2rust::header_src = "/usr/include/iconv.h:19"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:19"]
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
        _xmlNode, xmlAttrPtr, xmlDocPtr, xmlDtdPtr, xmlElementContentPtr, xmlEntityPtr,
        xmlEnumerationPtr, xmlNodePtr, xmlParserInputBufferPtr, xmlParserInputPtr,
        xmlSAXLocatorPtr,
    };
    use super::valid_h::xmlValidCtxt;
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "926:11"]
        pub fn xmlParseDTD(ExternalID: *const xmlChar, SystemID: *const xmlChar) -> xmlDtdPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:19"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:19"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:19"]
pub mod hash_h {
    #[c2rust::src_loc = "22:1"]
    pub type xmlHashTablePtr = *mut xmlHashTable;
    #[c2rust::src_loc = "21:1"]
    pub type xmlHashTable = _xmlHashTable;
    #[c2rust::src_loc = "69:1"]
    pub type xmlHashDeallocator =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "79:1"]
    pub type xmlHashCopier = Option<
        unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> *mut std::ffi::c_void,
    >;
    #[c2rust::src_loc = "88:1"]
    pub type xmlHashScanner = Option<
        unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, *const xmlChar) -> (),
    >;
    use super::dict_h::{xmlDict, xmlDictPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "21:16"]
        pub type _xmlHashTable;
        #[c2rust::src_loc = "108:11"]
        pub fn xmlHashCreateDict(size: std::ffi::c_int, dict: xmlDictPtr) -> xmlHashTablePtr;
        #[c2rust::src_loc = "111:11"]
        pub fn xmlHashFree(table: xmlHashTablePtr, f: xmlHashDeallocator);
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
        #[c2rust::src_loc = "141:11"]
        pub fn xmlHashAddEntry3(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            name3: *const xmlChar,
            userdata: *mut std::ffi::c_void,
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
        #[c2rust::src_loc = "179:11"]
        pub fn xmlHashLookup3(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            name3: *const xmlChar,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "206:11"]
        pub fn xmlHashCopy(table: xmlHashTablePtr, f: xmlHashCopier) -> xmlHashTablePtr;
        #[c2rust::src_loc = "211:11"]
        pub fn xmlHashScan(table: xmlHashTablePtr, f: xmlHashScanner, data: *mut std::ffi::c_void);
        #[c2rust::src_loc = "215:11"]
        pub fn xmlHashScan3(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            name3: *const xmlChar,
            f: xmlHashScanner,
            data: *mut std::ffi::c_void,
        );
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:19"]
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
    #[c2rust::src_loc = "29:1"]
    pub type xmlValidStatePtr = *mut xmlValidState;
    #[c2rust::src_loc = "81:1"]
    pub type xmlValidCtxtPtr = *mut xmlValidCtxt;
    #[c2rust::src_loc = "117:1"]
    pub type xmlNotationTable = _xmlHashTable;
    #[c2rust::src_loc = "118:1"]
    pub type xmlNotationTablePtr = *mut xmlNotationTable;
    #[c2rust::src_loc = "125:1"]
    pub type xmlElementTable = _xmlHashTable;
    #[c2rust::src_loc = "126:1"]
    pub type xmlElementTablePtr = *mut xmlElementTable;
    #[c2rust::src_loc = "133:1"]
    pub type xmlAttributeTable = _xmlHashTable;
    #[c2rust::src_loc = "134:1"]
    pub type xmlAttributeTablePtr = *mut xmlAttributeTable;
    #[c2rust::src_loc = "141:1"]
    pub type xmlIDTable = _xmlHashTable;
    #[c2rust::src_loc = "142:1"]
    pub type xmlIDTablePtr = *mut xmlIDTable;
    #[c2rust::src_loc = "149:1"]
    pub type xmlRefTable = _xmlHashTable;
    #[c2rust::src_loc = "150:1"]
    pub type xmlRefTablePtr = *mut xmlRefTable;
    #[c2rust::src_loc = "67:9"]
    pub const XML_CTXT_FINISH_DTD_0: std::ffi::c_uint = unsafe { 0xabcd1234 as std::ffi::c_uint };
    #[c2rust::src_loc = "73:9"]
    pub const XML_CTXT_FINISH_DTD_1: std::ffi::c_uint = unsafe { 0xabcd1235 as std::ffi::c_uint };
    use super::_xmlValidState;
    use super::hash_h::_xmlHashTable;
    use super::tree_h::{xmlDocPtr, xmlNodePtr};
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:19"]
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
        #[c2rust::src_loc = "53:11"]
        pub fn xmlAutomataNewState(am: xmlAutomataPtr) -> xmlAutomataStatePtr;
        #[c2rust::src_loc = "55:11"]
        pub fn xmlAutomataNewTransition(
            am: xmlAutomataPtr,
            from: xmlAutomataStatePtr,
            to: xmlAutomataStatePtr,
            token: *const xmlChar,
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
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlregexp.h:19"]
pub mod xmlregexp_h {
    #[c2rust::src_loc = "37:1"]
    pub type xmlRegExecCtxtPtr = *mut xmlRegExecCtxt;
    #[c2rust::src_loc = "36:1"]
    pub type xmlRegExecCtxt = _xmlRegExecCtxt;
    #[c2rust::src_loc = "29:1"]
    pub type xmlRegexpPtr = *mut xmlRegexp;
    #[c2rust::src_loc = "28:1"]
    pub type xmlRegexp = _xmlRegexp;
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
        #[c2rust::src_loc = "36:16"]
        pub type _xmlRegExecCtxt;
        #[c2rust::src_loc = "28:16"]
        pub type _xmlRegexp;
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
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:19"]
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
    use super::tree_h::{_xmlDoc, _xmlDtd, _xmlNode, xmlDoc, xmlElementType, xmlEntityPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:11"]
        pub fn xmlGetDocEntity(doc: *const xmlDoc, name: *const xmlChar) -> xmlEntityPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/list.h:19"]
pub mod list_h {
    #[c2rust::src_loc = "20:1"]
    pub type xmlLink = _xmlLink;
    #[c2rust::src_loc = "21:1"]
    pub type xmlLinkPtr = *mut xmlLink;
    #[c2rust::src_loc = "23:1"]
    pub type xmlList = _xmlList;
    #[c2rust::src_loc = "24:1"]
    pub type xmlListPtr = *mut xmlList;
    #[c2rust::src_loc = "32:1"]
    pub type xmlListDeallocator = Option<unsafe extern "C" fn(xmlLinkPtr) -> ()>;
    #[c2rust::src_loc = "42:1"]
    pub type xmlListDataCompare = Option<
        unsafe extern "C" fn(*const std::ffi::c_void, *const std::ffi::c_void) -> std::ffi::c_int,
    >;
    #[c2rust::src_loc = "52:1"]
    pub type xmlListWalker = Option<
        unsafe extern "C" fn(*const std::ffi::c_void, *mut std::ffi::c_void) -> std::ffi::c_int,
    >;
    extern "C" {
        #[c2rust::src_loc = "20:16"]
        pub type _xmlLink;
        #[c2rust::src_loc = "23:16"]
        pub type _xmlList;
        #[c2rust::src_loc = "55:11"]
        pub fn xmlListCreate(
            deallocator: xmlListDeallocator,
            compare: xmlListDataCompare,
        ) -> xmlListPtr;
        #[c2rust::src_loc = "58:11"]
        pub fn xmlListDelete(l: xmlListPtr);
        #[c2rust::src_loc = "71:11"]
        pub fn xmlListAppend(l: xmlListPtr, data: *mut std::ffi::c_void) -> std::ffi::c_int;
        #[c2rust::src_loc = "74:11"]
        pub fn xmlListRemoveFirst(l: xmlListPtr, data: *mut std::ffi::c_void) -> std::ffi::c_int;
        #[c2rust::src_loc = "85:11"]
        pub fn xmlListEmpty(l: xmlListPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "110:11"]
        pub fn xmlListWalk(l: xmlListPtr, walker: xmlListWalker, user: *mut std::ffi::c_void);
        #[c2rust::src_loc = "127:11"]
        pub fn xmlLinkGetData(lk: xmlLinkPtr) -> *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/chvalid.h:24"]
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
#[c2rust::header_src = "/usr/include/string.h:13"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "61:1"]
        pub fn memset(
            __s: *mut std::ffi::c_void,
            __c: std::ffi::c_int,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "149:1"]
        pub fn strcat(
            __dest: *mut std::ffi::c_char,
            __src: *const std::ffi::c_char,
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:19"]
pub mod globals_h {
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:21"]
pub mod uri_h {
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "54:11"]
        pub fn xmlBuildURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:24"]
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
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:16"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_size_t_h::size_t;
pub use self::chvalid_h::{
    _xmlChLRange, _xmlChRangeGroup, _xmlChSRange, xmlChLRange, xmlChRangeGroup, xmlChSRange,
    xmlCharInRange, xmlIsBaseCharGroup, xmlIsCombiningGroup, xmlIsDigitGroup, xmlIsExtenderGroup,
};
pub use self::dict_h::{_xmlDict, xmlDict, xmlDictLookup, xmlDictOwns, xmlDictPtr};
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc,
};
pub use self::entities_h::{
    _xmlEntity, xmlEntitiesTable, xmlEntitiesTablePtr, xmlEntityType, xmlGetDocEntity,
    XML_EXTERNAL_GENERAL_PARSED_ENTITY, XML_EXTERNAL_GENERAL_UNPARSED_ENTITY,
    XML_EXTERNAL_PARAMETER_ENTITY, XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_PREDEFINED_ENTITY,
};
use self::globals_h::{xmlFree, xmlMalloc, xmlRealloc};
pub use self::hash_h::{
    _xmlHashTable, xmlHashAddEntry, xmlHashAddEntry2, xmlHashAddEntry3, xmlHashCopier, xmlHashCopy,
    xmlHashCreateDict, xmlHashDeallocator, xmlHashFree, xmlHashLookup, xmlHashLookup2,
    xmlHashLookup3, xmlHashRemoveEntry, xmlHashRemoveEntry2, xmlHashScan, xmlHashScan3,
    xmlHashScanner, xmlHashTable, xmlHashTablePtr, xmlHashUpdateEntry,
};
pub use self::iconv_h::iconv_t;
pub use self::list_h::{
    _xmlLink, _xmlList, xmlLink, xmlLinkGetData, xmlLinkPtr, xmlList, xmlListAppend, xmlListCreate,
    xmlListDataCompare, xmlListDeallocator, xmlListDelete, xmlListEmpty, xmlListPtr,
    xmlListRemoveFirst, xmlListWalk, xmlListWalker,
};
use self::parserInternals_h::xmlStringCurrentChar;
pub use self::parser_h::{
    _xmlParserCtxt, _xmlParserInput, _xmlParserNodeInfo, _xmlParserNodeInfoSeq, _xmlSAXHandler,
    _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc, charactersSAXFunc, commentSAXFunc,
    elementDeclSAXFunc, endDocumentSAXFunc, endElementNsSAX2Func, endElementSAXFunc,
    entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc, getEntitySAXFunc,
    getParameterEntitySAXFunc, hasExternalSubsetSAXFunc, hasInternalSubsetSAXFunc,
    ignorableWhitespaceSAXFunc, internalSubsetSAXFunc, isStandaloneSAXFunc, notationDeclSAXFunc,
    processingInstructionSAXFunc, referenceSAXFunc, resolveEntitySAXFunc,
    setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementNsSAX2Func, startElementSAXFunc,
    unparsedEntityDeclSAXFunc, warningSAXFunc, xmlParseDTD, xmlParserInputDeallocate,
    xmlParserInputState, xmlParserMode, xmlParserNodeInfo, xmlParserNodeInfoSeq,
    XML_PARSER_ATTRIBUTE_VALUE, XML_PARSER_CDATA_SECTION, XML_PARSER_COMMENT, XML_PARSER_CONTENT,
    XML_PARSER_DTD, XML_PARSER_END_TAG, XML_PARSER_ENTITY_DECL, XML_PARSER_ENTITY_VALUE,
    XML_PARSER_EOF, XML_PARSER_EPILOG, XML_PARSER_IGNORE, XML_PARSER_MISC, XML_PARSER_PI,
    XML_PARSER_PROLOG, XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START, XML_PARSER_START_TAG,
    XML_PARSER_SYSTEM_LITERAL, XML_PARSE_DOM, XML_PARSE_PUSH_DOM, XML_PARSE_PUSH_SAX,
    XML_PARSE_READER, XML_PARSE_SAX, XML_PARSE_UNKNOWN,
};
use self::string_h::{memset, strcat, strcmp, strlen};
pub use self::tree_h::{
    _xmlAttr, _xmlAttribute, _xmlBuf, _xmlBuffer, _xmlDoc, _xmlDtd, _xmlElement,
    _xmlElementContent, _xmlEnumeration, _xmlID, _xmlNode, _xmlNotation, _xmlNs, _xmlRef, xmlAttr,
    xmlAttrPtr, xmlAttribute, xmlAttributeDefault, xmlAttributePtr, xmlAttributeType, xmlBuf,
    xmlBufPtr, xmlBuffer, xmlBufferAllocationScheme, xmlBufferPtr, xmlBufferWriteCHAR,
    xmlBufferWriteChar, xmlBufferWriteQuotedString, xmlBuildQName, xmlDoc, xmlDocGetRootElement,
    xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElement, xmlElementContent, xmlElementContentOccur,
    xmlElementContentPtr, xmlElementContentType, xmlElementPtr, xmlElementType, xmlElementTypeVal,
    xmlEntity, xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr, xmlFreeNode, xmlGetLineNo, xmlID,
    xmlIDPtr, xmlIsBlankNode, xmlNewDocNode, xmlNode, xmlNodeListGetString, xmlNodePtr,
    xmlNotation, xmlNotationPtr, xmlNs, xmlNsPtr, xmlNsType, xmlParserCtxt, xmlParserCtxtPtr,
    xmlParserInput, xmlParserInputBuffer, xmlParserInputBufferPtr, xmlParserInputPtr, xmlRef,
    xmlRefPtr, xmlSAXLocator, xmlSAXLocatorPtr, xmlSplitQName2, xmlSplitQName3, xmlUnlinkNode,
    C2RustUnnamed, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES,
    XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_FIXED, XML_ATTRIBUTE_ID,
    XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_IMPLIED, XML_ATTRIBUTE_NMTOKEN,
    XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NONE, XML_ATTRIBUTE_NOTATION,
    XML_ATTRIBUTE_REQUIRED, XML_BUFFER_ALLOC_BOUNDED, XML_BUFFER_ALLOC_DOUBLEIT,
    XML_BUFFER_ALLOC_EXACT, XML_BUFFER_ALLOC_HYBRID, XML_BUFFER_ALLOC_IMMUTABLE,
    XML_BUFFER_ALLOC_IO, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE,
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
use self::uri_h::xmlBuildURI;
pub use self::valid_h::{
    _xmlValidCtxt, xmlAttributeTable, xmlAttributeTablePtr, xmlElementTable, xmlElementTablePtr,
    xmlIDTable, xmlIDTablePtr, xmlNotationTable, xmlNotationTablePtr, xmlRefTable, xmlRefTablePtr,
    xmlValidCtxt, xmlValidCtxtPtr, xmlValidState, xmlValidStatePtr, xmlValidityErrorFunc,
    xmlValidityWarningFunc, XML_CTXT_FINISH_DTD_0, XML_CTXT_FINISH_DTD_1,
};
pub use self::xmlIO_h::{_xmlParserInputBuffer, xmlInputCloseCallback, xmlInputReadCallback};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataCompile, xmlAutomataGetInitState,
    xmlAutomataNewEpsilon, xmlAutomataNewState, xmlAutomataNewTransition, xmlAutomataPtr,
    xmlAutomataSetFinalState, xmlAutomataState, xmlAutomataStatePtr, xmlFreeAutomata,
    xmlNewAutomata,
};
pub use self::xmlerror_h::{
    __xmlRaiseError, _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlGenericErrorFunc,
    xmlParserErrors, xmlStructuredErrorFunc, C2RustUnnamed_0, XML_BUF_OVERFLOW,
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
    xmlRegExecPushString, xmlRegFreeExecCtxt, xmlRegFreeRegexp, xmlRegNewExecCtxt, xmlRegexp,
    xmlRegexpIsDeterminist, xmlRegexpPtr,
};
pub use self::xmlstring_h::{xmlChar, xmlStrEqual, xmlStrdup, xmlStrlen, xmlStrncmp, xmlStrndup};
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "266:16"]
pub struct _xmlValidState {
    pub elemDecl: xmlElementPtr,
    pub node: xmlNodePtr,
    pub exec: xmlRegExecCtxtPtr,
}
#[c2rust::src_loc = "2837:1"]
pub type xmlRemoveMemo = xmlRemoveMemo_t;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "2837:16"]
pub struct xmlRemoveMemo_t {
    pub l: xmlListPtr,
    pub ap: xmlAttrPtr,
}
#[c2rust::src_loc = "2843:1"]
pub type xmlRemoveMemoPtr = *mut xmlRemoveMemo;
#[c2rust::src_loc = "2845:1"]
pub type xmlValidateMemo = xmlValidateMemo_t;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "2845:16"]
pub struct xmlValidateMemo_t {
    pub ctxt: xmlValidCtxtPtr,
    pub name: *const xmlChar,
}
#[c2rust::src_loc = "2851:1"]
pub type xmlValidateMemoPtr = *mut xmlValidateMemo;
#[c2rust::src_loc = "57:1"]
unsafe extern "C" fn xmlVErrMemory(mut ctxt: xmlValidCtxtPtr, mut extra: *const std::ffi::c_char) {
    let mut channel: xmlGenericErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t);
    let mut pctxt: xmlParserCtxtPtr = NULL as xmlParserCtxtPtr;
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if !ctxt.is_null() {
        channel = (*ctxt).error as xmlGenericErrorFunc;
        data = (*ctxt).userData;
        if (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_0 || (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_1
        {
            let mut delta: std::ffi::c_long = (ctxt as *mut std::ffi::c_char)
                .offset_from((*ctxt).userData as *mut std::ffi::c_char)
                as std::ffi::c_long;
            if delta > 0 as std::ffi::c_long && delta < 250 as std::ffi::c_long {
                pctxt = (*ctxt).userData as xmlParserCtxtPtr;
            }
        }
    }
    if !extra.is_null() {
        __xmlRaiseError(
            ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                NULL as libc::intptr_t,
            ),
            channel,
            data,
            pctxt as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_VALID as std::ffi::c_int,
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
            ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                NULL as libc::intptr_t,
            ),
            channel,
            data,
            pctxt as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_VALID as std::ffi::c_int,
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
#[c2rust::src_loc = "96:1"]
unsafe extern "C" fn xmlErrValid(
    mut ctxt: xmlValidCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut extra: *const std::ffi::c_char,
) {
    let mut channel: xmlGenericErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t);
    let mut pctxt: xmlParserCtxtPtr = NULL as xmlParserCtxtPtr;
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if !ctxt.is_null() {
        channel = (*ctxt).error as xmlGenericErrorFunc;
        data = (*ctxt).userData;
        if (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_0 || (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_1
        {
            let mut delta: std::ffi::c_long = (ctxt as *mut std::ffi::c_char)
                .offset_from((*ctxt).userData as *mut std::ffi::c_char)
                as std::ffi::c_long;
            if delta > 0 as std::ffi::c_long && delta < 250 as std::ffi::c_long {
                pctxt = (*ctxt).userData as xmlParserCtxtPtr;
            }
        }
    }
    if !extra.is_null() {
        __xmlRaiseError(
            ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                NULL as libc::intptr_t,
            ),
            channel,
            data,
            pctxt as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_VALID as std::ffi::c_int,
            error as std::ffi::c_int,
            XML_ERR_ERROR,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            extra,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            msg,
            extra,
        );
    } else {
        __xmlRaiseError(
            ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                NULL as libc::intptr_t,
            ),
            channel,
            data,
            pctxt as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_VALID as std::ffi::c_int,
            error as std::ffi::c_int,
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
    };
}
#[c2rust::src_loc = "140:1"]
unsafe extern "C" fn xmlErrValidNode(
    mut ctxt: xmlValidCtxtPtr,
    mut node: xmlNodePtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
    mut str3: *const xmlChar,
) {
    let mut schannel: xmlStructuredErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    let mut channel: xmlGenericErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t);
    let mut pctxt: xmlParserCtxtPtr = NULL as xmlParserCtxtPtr;
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if !ctxt.is_null() {
        channel = (*ctxt).error as xmlGenericErrorFunc;
        data = (*ctxt).userData;
        if (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_0 || (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_1
        {
            let mut delta: std::ffi::c_long = (ctxt as *mut std::ffi::c_char)
                .offset_from((*ctxt).userData as *mut std::ffi::c_char)
                as std::ffi::c_long;
            if delta > 0 as std::ffi::c_long && delta < 250 as std::ffi::c_long {
                pctxt = (*ctxt).userData as xmlParserCtxtPtr;
            }
        }
    }
    __xmlRaiseError(
        schannel,
        channel,
        data,
        pctxt as *mut std::ffi::c_void,
        node as *mut std::ffi::c_void,
        XML_FROM_VALID as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_ERROR,
        NULL as *const std::ffi::c_char,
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
#[c2rust::src_loc = "183:1"]
unsafe extern "C" fn xmlErrValidNodeNr(
    mut ctxt: xmlValidCtxtPtr,
    mut node: xmlNodePtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut int2: std::ffi::c_int,
    mut str3: *const xmlChar,
) {
    let mut schannel: xmlStructuredErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    let mut channel: xmlGenericErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t);
    let mut pctxt: xmlParserCtxtPtr = NULL as xmlParserCtxtPtr;
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if !ctxt.is_null() {
        channel = (*ctxt).error as xmlGenericErrorFunc;
        data = (*ctxt).userData;
        if (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_0 || (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_1
        {
            let mut delta: std::ffi::c_long = (ctxt as *mut std::ffi::c_char)
                .offset_from((*ctxt).userData as *mut std::ffi::c_char)
                as std::ffi::c_long;
            if delta > 0 as std::ffi::c_long && delta < 250 as std::ffi::c_long {
                pctxt = (*ctxt).userData as xmlParserCtxtPtr;
            }
        }
    }
    __xmlRaiseError(
        schannel,
        channel,
        data,
        pctxt as *mut std::ffi::c_void,
        node as *mut std::ffi::c_void,
        XML_FROM_VALID as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_ERROR,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        str1 as *const std::ffi::c_char,
        str3 as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        int2,
        0 as std::ffi::c_int,
        msg,
        str1,
        int2,
        str3,
    );
}
#[c2rust::src_loc = "224:1"]
unsafe extern "C" fn xmlErrValidWarning(
    mut ctxt: xmlValidCtxtPtr,
    mut node: xmlNodePtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
    mut str3: *const xmlChar,
) {
    let mut schannel: xmlStructuredErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    let mut channel: xmlGenericErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t);
    let mut pctxt: xmlParserCtxtPtr = NULL as xmlParserCtxtPtr;
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if !ctxt.is_null() {
        channel = (*ctxt).warning as xmlGenericErrorFunc;
        data = (*ctxt).userData;
        if (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_0 || (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_1
        {
            let mut delta: std::ffi::c_long = (ctxt as *mut std::ffi::c_char)
                .offset_from((*ctxt).userData as *mut std::ffi::c_char)
                as std::ffi::c_long;
            if delta > 0 as std::ffi::c_long && delta < 250 as std::ffi::c_long {
                pctxt = (*ctxt).userData as xmlParserCtxtPtr;
            }
        }
    }
    __xmlRaiseError(
        schannel,
        channel,
        data,
        pctxt as *mut std::ffi::c_void,
        node as *mut std::ffi::c_void,
        XML_FROM_VALID as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_WARNING,
        NULL as *const std::ffi::c_char,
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
unsafe extern "C" fn vstateVPush(
    mut ctxt: xmlValidCtxtPtr,
    mut elemDecl: xmlElementPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    if (*ctxt).vstateMax == 0 as std::ffi::c_int || ((*ctxt).vstateTab).is_null() {
        (*ctxt).vstateMax = 10 as std::ffi::c_int;
        (*ctxt).vstateTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).vstateMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlValidState>() as size_t),
        ) as *mut xmlValidState;
        if ((*ctxt).vstateTab).is_null() {
            xmlVErrMemory(
                ctxt,
                b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    if (*ctxt).vstateNr >= (*ctxt).vstateMax {
        let mut tmp: *mut xmlValidState = 0 as *mut xmlValidState;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).vstateTab as *mut std::ffi::c_void,
            ((2 as std::ffi::c_int * (*ctxt).vstateMax) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlValidState>() as size_t),
        ) as *mut xmlValidState;
        if tmp.is_null() {
            xmlVErrMemory(
                ctxt,
                b"realloc failed\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*ctxt).vstateMax *= 2 as std::ffi::c_int;
        (*ctxt).vstateTab = tmp;
    }
    (*ctxt).vstate =
        &mut *((*ctxt).vstateTab).offset((*ctxt).vstateNr as isize) as *mut xmlValidState;
    let ref mut fresh0 = (*((*ctxt).vstateTab).offset((*ctxt).vstateNr as isize)).elemDecl;
    *fresh0 = elemDecl;
    let ref mut fresh1 = (*((*ctxt).vstateTab).offset((*ctxt).vstateNr as isize)).node;
    *fresh1 = node;
    if !elemDecl.is_null()
        && (*elemDecl).etype as std::ffi::c_uint
            == XML_ELEMENT_TYPE_ELEMENT as std::ffi::c_int as std::ffi::c_uint
    {
        if ((*elemDecl).contModel).is_null() {
            xmlValidBuildContentModel(ctxt, elemDecl);
        }
        if !((*elemDecl).contModel).is_null() {
            let ref mut fresh2 = (*((*ctxt).vstateTab).offset((*ctxt).vstateNr as isize)).exec;
            *fresh2 = xmlRegNewExecCtxt(
                (*elemDecl).contModel,
                ::core::mem::transmute::<libc::intptr_t, xmlRegExecCallbacks>(
                    NULL as libc::intptr_t,
                ),
                NULL as *mut std::ffi::c_void,
            );
        } else {
            let ref mut fresh3 = (*((*ctxt).vstateTab).offset((*ctxt).vstateNr as isize)).exec;
            *fresh3 = NULL as xmlRegExecCtxtPtr;
            xmlErrValidNode(
                ctxt,
                elemDecl as xmlNodePtr,
                XML_ERR_INTERNAL_ERROR,
                b"Failed to build content model regexp for %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*node).name,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
    }
    let fresh4 = (*ctxt).vstateNr;
    (*ctxt).vstateNr = (*ctxt).vstateNr + 1;
    return fresh4;
}
#[c2rust::src_loc = "317:1"]
unsafe extern "C" fn vstateVPop(mut ctxt: xmlValidCtxtPtr) -> std::ffi::c_int {
    let mut elemDecl: xmlElementPtr = 0 as *mut xmlElement;
    if (*ctxt).vstateNr < 1 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).vstateNr -= 1;
    elemDecl = (*((*ctxt).vstateTab).offset((*ctxt).vstateNr as isize)).elemDecl;
    let ref mut fresh5 = (*((*ctxt).vstateTab).offset((*ctxt).vstateNr as isize)).elemDecl;
    *fresh5 = NULL as xmlElementPtr;
    let ref mut fresh6 = (*((*ctxt).vstateTab).offset((*ctxt).vstateNr as isize)).node;
    *fresh6 = NULL as xmlNodePtr;
    if !elemDecl.is_null()
        && (*elemDecl).etype as std::ffi::c_uint
            == XML_ELEMENT_TYPE_ELEMENT as std::ffi::c_int as std::ffi::c_uint
    {
        xmlRegFreeExecCtxt((*((*ctxt).vstateTab).offset((*ctxt).vstateNr as isize)).exec);
    }
    let ref mut fresh7 = (*((*ctxt).vstateTab).offset((*ctxt).vstateNr as isize)).exec;
    *fresh7 = NULL as xmlRegExecCtxtPtr;
    if (*ctxt).vstateNr >= 1 as std::ffi::c_int {
        (*ctxt).vstate = &mut *((*ctxt).vstateTab)
            .offset(((*ctxt).vstateNr - 1 as std::ffi::c_int) as isize)
            as *mut xmlValidState;
    } else {
        (*ctxt).vstate = NULL as *mut xmlValidState;
    }
    return (*ctxt).vstateNr;
}
#[c2rust::src_loc = "436:1"]
unsafe extern "C" fn nodeVPush(
    mut ctxt: xmlValidCtxtPtr,
    mut value: xmlNodePtr,
) -> std::ffi::c_int {
    if (*ctxt).nodeMax <= 0 as std::ffi::c_int {
        (*ctxt).nodeMax = 4 as std::ffi::c_int;
        (*ctxt).nodeTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).nodeMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if ((*ctxt).nodeTab).is_null() {
            xmlVErrMemory(
                ctxt,
                b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
            );
            (*ctxt).nodeMax = 0 as std::ffi::c_int;
            return 0 as std::ffi::c_int;
        }
    }
    if (*ctxt).nodeNr >= (*ctxt).nodeMax {
        let mut tmp: *mut xmlNodePtr = 0 as *mut xmlNodePtr;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).nodeTab as *mut std::ffi::c_void,
            (((*ctxt).nodeMax * 2 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if tmp.is_null() {
            xmlVErrMemory(
                ctxt,
                b"realloc failed\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
        (*ctxt).nodeMax *= 2 as std::ffi::c_int;
        (*ctxt).nodeTab = tmp;
    }
    let ref mut fresh8 = *((*ctxt).nodeTab).offset((*ctxt).nodeNr as isize);
    *fresh8 = value;
    (*ctxt).node = value;
    let fresh9 = (*ctxt).nodeNr;
    (*ctxt).nodeNr = (*ctxt).nodeNr + 1;
    return fresh9;
}
#[c2rust::src_loc = "465:1"]
unsafe extern "C" fn nodeVPop(mut ctxt: xmlValidCtxtPtr) -> xmlNodePtr {
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    if (*ctxt).nodeNr <= 0 as std::ffi::c_int {
        return 0 as xmlNodePtr;
    }
    (*ctxt).nodeNr -= 1;
    if (*ctxt).nodeNr > 0 as std::ffi::c_int {
        (*ctxt).node = *((*ctxt).nodeTab).offset(((*ctxt).nodeNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).node = NULL as xmlNodePtr;
    }
    ret = *((*ctxt).nodeTab).offset((*ctxt).nodeNr as isize);
    let ref mut fresh10 = *((*ctxt).nodeTab).offset((*ctxt).nodeNr as isize);
    *fresh10 = NULL as xmlNodePtr;
    return ret;
}
#[c2rust::src_loc = "658:1"]
unsafe extern "C" fn xmlValidBuildAContentModel(
    mut content: xmlElementContentPtr,
    mut ctxt: xmlValidCtxtPtr,
    mut name: *const xmlChar,
) -> std::ffi::c_int {
    if content.is_null() {
        xmlErrValidNode(
            ctxt,
            NULL as xmlNodePtr,
            XML_ERR_INTERNAL_ERROR,
            b"Found NULL content in content model of %s\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return 0 as std::ffi::c_int;
    }
    match (*content).type_0 as std::ffi::c_uint {
        1 => {
            xmlErrValidNode(
                ctxt,
                NULL as xmlNodePtr,
                XML_ERR_INTERNAL_ERROR,
                b"Found PCDATA in content model of %s\n\0" as *const u8 as *const std::ffi::c_char,
                name,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            return 0 as std::ffi::c_int;
        }
        2 => {
            let mut oldstate: xmlAutomataStatePtr = (*ctxt).state;
            let mut fn_0: [xmlChar; 50] = [0; 50];
            let mut fullname: *mut xmlChar = 0 as *mut xmlChar;
            fullname = xmlBuildQName(
                (*content).name,
                (*content).prefix,
                fn_0.as_mut_ptr(),
                50 as std::ffi::c_int,
            );
            if fullname.is_null() {
                xmlVErrMemory(
                    ctxt,
                    b"Building content model\0" as *const u8 as *const std::ffi::c_char,
                );
                return 0 as std::ffi::c_int;
            }
            match (*content).ocur as std::ffi::c_uint {
                1 => {
                    (*ctxt).state = xmlAutomataNewTransition(
                        (*ctxt).am,
                        (*ctxt).state,
                        NULL as xmlAutomataStatePtr,
                        fullname,
                        NULL as *mut std::ffi::c_void,
                    );
                }
                2 => {
                    (*ctxt).state = xmlAutomataNewTransition(
                        (*ctxt).am,
                        (*ctxt).state,
                        NULL as xmlAutomataStatePtr,
                        fullname,
                        NULL as *mut std::ffi::c_void,
                    );
                    xmlAutomataNewEpsilon((*ctxt).am, oldstate, (*ctxt).state);
                }
                4 => {
                    (*ctxt).state = xmlAutomataNewTransition(
                        (*ctxt).am,
                        (*ctxt).state,
                        NULL as xmlAutomataStatePtr,
                        fullname,
                        NULL as *mut std::ffi::c_void,
                    );
                    xmlAutomataNewTransition(
                        (*ctxt).am,
                        (*ctxt).state,
                        (*ctxt).state,
                        fullname,
                        NULL as *mut std::ffi::c_void,
                    );
                }
                3 => {
                    (*ctxt).state = xmlAutomataNewEpsilon(
                        (*ctxt).am,
                        (*ctxt).state,
                        NULL as xmlAutomataStatePtr,
                    );
                    xmlAutomataNewTransition(
                        (*ctxt).am,
                        (*ctxt).state,
                        (*ctxt).state,
                        fullname,
                        NULL as *mut std::ffi::c_void,
                    );
                }
                _ => {}
            }
            if fullname != fn_0.as_mut_ptr() && fullname != (*content).name as *mut xmlChar {
                xmlFree.expect("non-null function pointer")(fullname as *mut std::ffi::c_void);
            }
        }
        3 => {
            let mut oldstate_0: xmlAutomataStatePtr = 0 as *mut xmlAutomataState;
            let mut oldend: xmlAutomataStatePtr = 0 as *mut xmlAutomataState;
            let mut ocur: xmlElementContentOccur = 0 as xmlElementContentOccur;
            oldstate_0 = (*ctxt).state;
            ocur = (*content).ocur;
            if ocur as std::ffi::c_uint
                != XML_ELEMENT_CONTENT_ONCE as std::ffi::c_int as std::ffi::c_uint
            {
                (*ctxt).state =
                    xmlAutomataNewEpsilon((*ctxt).am, oldstate_0, NULL as xmlAutomataStatePtr);
                oldstate_0 = (*ctxt).state;
            }
            loop {
                xmlValidBuildAContentModel((*content).c1 as xmlElementContentPtr, ctxt, name);
                content = (*content).c2 as xmlElementContentPtr;
                if !((*content).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_SEQ as std::ffi::c_int as std::ffi::c_uint
                    && (*content).ocur as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_ONCE as std::ffi::c_int as std::ffi::c_uint)
                {
                    break;
                }
            }
            xmlValidBuildAContentModel(content, ctxt, name);
            oldend = (*ctxt).state;
            (*ctxt).state = xmlAutomataNewEpsilon((*ctxt).am, oldend, NULL as xmlAutomataStatePtr);
            match ocur as std::ffi::c_uint {
                2 => {
                    xmlAutomataNewEpsilon((*ctxt).am, oldstate_0, (*ctxt).state);
                }
                3 => {
                    xmlAutomataNewEpsilon((*ctxt).am, oldstate_0, (*ctxt).state);
                    xmlAutomataNewEpsilon((*ctxt).am, oldend, oldstate_0);
                }
                4 => {
                    xmlAutomataNewEpsilon((*ctxt).am, oldend, oldstate_0);
                }
                1 | _ => {}
            }
        }
        4 => {
            let mut oldstate_1: xmlAutomataStatePtr = 0 as *mut xmlAutomataState;
            let mut oldend_0: xmlAutomataStatePtr = 0 as *mut xmlAutomataState;
            let mut ocur_0: xmlElementContentOccur = 0 as xmlElementContentOccur;
            ocur_0 = (*content).ocur;
            if ocur_0 as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_PLUS as std::ffi::c_int as std::ffi::c_uint
                || ocur_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_MULT as std::ffi::c_int as std::ffi::c_uint
            {
                (*ctxt).state =
                    xmlAutomataNewEpsilon((*ctxt).am, (*ctxt).state, NULL as xmlAutomataStatePtr);
            }
            oldstate_1 = (*ctxt).state;
            oldend_0 = xmlAutomataNewState((*ctxt).am);
            loop {
                (*ctxt).state = oldstate_1;
                xmlValidBuildAContentModel((*content).c1 as xmlElementContentPtr, ctxt, name);
                xmlAutomataNewEpsilon((*ctxt).am, (*ctxt).state, oldend_0);
                content = (*content).c2 as xmlElementContentPtr;
                if !((*content).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                    && (*content).ocur as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_ONCE as std::ffi::c_int as std::ffi::c_uint)
                {
                    break;
                }
            }
            (*ctxt).state = oldstate_1;
            xmlValidBuildAContentModel(content, ctxt, name);
            xmlAutomataNewEpsilon((*ctxt).am, (*ctxt).state, oldend_0);
            (*ctxt).state =
                xmlAutomataNewEpsilon((*ctxt).am, oldend_0, NULL as xmlAutomataStatePtr);
            match ocur_0 as std::ffi::c_uint {
                2 => {
                    xmlAutomataNewEpsilon((*ctxt).am, oldstate_1, (*ctxt).state);
                }
                3 => {
                    xmlAutomataNewEpsilon((*ctxt).am, oldstate_1, (*ctxt).state);
                    xmlAutomataNewEpsilon((*ctxt).am, oldend_0, oldstate_1);
                }
                4 => {
                    xmlAutomataNewEpsilon((*ctxt).am, oldend_0, oldstate_1);
                }
                1 | _ => {}
            }
        }
        _ => {
            xmlErrValid(
                ctxt,
                XML_ERR_INTERNAL_ERROR,
                b"ContentModel broken for element %s\n\0" as *const u8 as *const std::ffi::c_char,
                name as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "812:1"]
pub unsafe extern "C" fn xmlValidBuildContentModel(
    mut ctxt: xmlValidCtxtPtr,
    mut elem: xmlElementPtr,
) -> std::ffi::c_int {
    if ctxt.is_null() || elem.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*elem).type_0 as std::ffi::c_uint != XML_ELEMENT_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if (*elem).etype as std::ffi::c_uint
        != XML_ELEMENT_TYPE_ELEMENT as std::ffi::c_int as std::ffi::c_uint
    {
        return 1 as std::ffi::c_int;
    }
    if !((*elem).contModel).is_null() {
        if xmlRegexpIsDeterminist((*elem).contModel) == 0 {
            (*ctxt).valid = 0 as std::ffi::c_int;
            return 0 as std::ffi::c_int;
        }
        return 1 as std::ffi::c_int;
    }
    (*ctxt).am = xmlNewAutomata();
    if ((*ctxt).am).is_null() {
        xmlErrValidNode(
            ctxt,
            elem as xmlNodePtr,
            XML_ERR_INTERNAL_ERROR,
            b"Cannot create automata for element %s\n\0" as *const u8 as *const std::ffi::c_char,
            (*elem).name,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return 0 as std::ffi::c_int;
    }
    (*ctxt).state = xmlAutomataGetInitState((*ctxt).am);
    xmlValidBuildAContentModel((*elem).content, ctxt, (*elem).name);
    xmlAutomataSetFinalState((*ctxt).am, (*ctxt).state);
    (*elem).contModel = xmlAutomataCompile((*ctxt).am);
    if xmlRegexpIsDeterminist((*elem).contModel) != 1 as std::ffi::c_int {
        let mut expr: [std::ffi::c_char; 5000] = [0; 5000];
        expr[0 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
        xmlSnprintfElementContent(
            expr.as_mut_ptr(),
            5000 as std::ffi::c_int,
            (*elem).content,
            1 as std::ffi::c_int,
        );
        xmlErrValidNode(
            ctxt,
            elem as xmlNodePtr,
            XML_DTD_CONTENT_NOT_DETERMINIST,
            b"Content model of %s is not determinist: %s\n\0" as *const u8
                as *const std::ffi::c_char,
            (*elem).name,
            expr.as_mut_ptr() as *mut xmlChar,
            NULL as *const xmlChar,
        );
        (*ctxt).valid = 0 as std::ffi::c_int;
        (*ctxt).state = NULL as xmlAutomataStatePtr;
        xmlFreeAutomata((*ctxt).am);
        (*ctxt).am = NULL as xmlAutomataPtr;
        return 0 as std::ffi::c_int;
    }
    (*ctxt).state = NULL as xmlAutomataStatePtr;
    xmlFreeAutomata((*ctxt).am);
    (*ctxt).am = NULL as xmlAutomataPtr;
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "880:1"]
pub unsafe extern "C" fn xmlNewValidCtxt() -> xmlValidCtxtPtr {
    let mut ret: xmlValidCtxtPtr = 0 as *mut xmlValidCtxt;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlValidCtxt>() as size_t
    ) as xmlValidCtxtPtr;
    if ret.is_null() {
        xmlVErrMemory(
            NULL as xmlValidCtxtPtr,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlValidCtxtPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlValidCtxt>() as size_t,
    );
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "899:1"]
pub unsafe extern "C" fn xmlFreeValidCtxt(mut cur: xmlValidCtxtPtr) {
    if !((*cur).vstateTab).is_null() {
        xmlFree.expect("non-null function pointer")((*cur).vstateTab as *mut std::ffi::c_void);
    }
    if !((*cur).nodeTab).is_null() {
        xmlFree.expect("non-null function pointer")((*cur).nodeTab as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "920:1"]
pub unsafe extern "C" fn xmlNewDocElementContent(
    mut doc: xmlDocPtr,
    mut name: *const xmlChar,
    mut type_0: xmlElementContentType,
) -> xmlElementContentPtr {
    let mut ret: xmlElementContentPtr = 0 as *mut xmlElementContent;
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if !doc.is_null() {
        dict = (*doc).dict as xmlDictPtr;
    }
    match type_0 as std::ffi::c_uint {
        2 => {
            if name.is_null() {
                xmlErrValid(
                    NULL as xmlValidCtxtPtr,
                    XML_ERR_INTERNAL_ERROR,
                    b"xmlNewElementContent : name == NULL !\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
            }
        }
        1 | 3 | 4 => {
            if !name.is_null() {
                xmlErrValid(
                    NULL as xmlValidCtxtPtr,
                    XML_ERR_INTERNAL_ERROR,
                    b"xmlNewElementContent : name != NULL !\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
            }
        }
        _ => {
            xmlErrValid(
                NULL as xmlValidCtxtPtr,
                XML_ERR_INTERNAL_ERROR,
                b"Internal: ELEMENT content corrupted invalid type\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const std::ffi::c_char,
            );
            return 0 as xmlElementContentPtr;
        }
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlElementContent>() as size_t
    ) as xmlElementContentPtr;
    if ret.is_null() {
        xmlVErrMemory(
            NULL as xmlValidCtxtPtr,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlElementContentPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlElementContent>() as size_t,
    );
    (*ret).type_0 = type_0;
    (*ret).ocur = XML_ELEMENT_CONTENT_ONCE;
    if !name.is_null() {
        let mut l: std::ffi::c_int = 0;
        let mut tmp: *const xmlChar = 0 as *const xmlChar;
        tmp = xmlSplitQName3(name, &mut l);
        if tmp.is_null() {
            if dict.is_null() {
                (*ret).name = xmlStrdup(name);
            } else {
                (*ret).name = xmlDictLookup(dict, name, -(1 as std::ffi::c_int));
            }
        } else if dict.is_null() {
            (*ret).prefix = xmlStrndup(name, l);
            (*ret).name = xmlStrdup(tmp);
        } else {
            (*ret).prefix = xmlDictLookup(dict, name, l);
            (*ret).name = xmlDictLookup(dict, tmp, -(1 as std::ffi::c_int));
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "993:1"]
pub unsafe extern "C" fn xmlNewElementContent(
    mut name: *const xmlChar,
    mut type_0: xmlElementContentType,
) -> xmlElementContentPtr {
    return xmlNewDocElementContent(NULL as xmlDocPtr, name, type_0);
}
#[no_mangle]
#[c2rust::src_loc = "1007:1"]
pub unsafe extern "C" fn xmlCopyDocElementContent(
    mut doc: xmlDocPtr,
    mut cur: xmlElementContentPtr,
) -> xmlElementContentPtr {
    let mut ret: xmlElementContentPtr = NULL as xmlElementContentPtr;
    let mut prev: xmlElementContentPtr = NULL as xmlElementContentPtr;
    let mut tmp: xmlElementContentPtr = 0 as *mut xmlElementContent;
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if cur.is_null() {
        return 0 as xmlElementContentPtr;
    }
    if !doc.is_null() {
        dict = (*doc).dict as xmlDictPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlElementContent>() as size_t
    ) as xmlElementContentPtr;
    if ret.is_null() {
        xmlVErrMemory(
            NULL as xmlValidCtxtPtr,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlElementContentPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlElementContent>() as size_t,
    );
    (*ret).type_0 = (*cur).type_0;
    (*ret).ocur = (*cur).ocur;
    if !((*cur).name).is_null() {
        if !dict.is_null() {
            (*ret).name = xmlDictLookup(dict, (*cur).name, -(1 as std::ffi::c_int));
        } else {
            (*ret).name = xmlStrdup((*cur).name);
        }
    }
    if !((*cur).prefix).is_null() {
        if !dict.is_null() {
            (*ret).prefix = xmlDictLookup(dict, (*cur).prefix, -(1 as std::ffi::c_int));
        } else {
            (*ret).prefix = xmlStrdup((*cur).prefix);
        }
    }
    if !((*cur).c1).is_null() {
        (*ret).c1 = xmlCopyDocElementContent(doc, (*cur).c1 as xmlElementContentPtr)
            as *mut _xmlElementContent;
    }
    if !((*ret).c1).is_null() {
        (*(*ret).c1).parent = ret as *mut _xmlElementContent;
    }
    if !((*cur).c2).is_null() {
        prev = ret;
        cur = (*cur).c2 as xmlElementContentPtr;
        while !cur.is_null() {
            tmp = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
                xmlElementContent,
            >() as size_t) as xmlElementContentPtr;
            if tmp.is_null() {
                xmlVErrMemory(
                    NULL as xmlValidCtxtPtr,
                    b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
                );
                return ret;
            }
            memset(
                tmp as *mut std::ffi::c_void,
                0 as std::ffi::c_int,
                ::core::mem::size_of::<xmlElementContent>() as size_t,
            );
            (*tmp).type_0 = (*cur).type_0;
            (*tmp).ocur = (*cur).ocur;
            (*prev).c2 = tmp as *mut _xmlElementContent;
            if !((*cur).name).is_null() {
                if !dict.is_null() {
                    (*tmp).name = xmlDictLookup(dict, (*cur).name, -(1 as std::ffi::c_int));
                } else {
                    (*tmp).name = xmlStrdup((*cur).name);
                }
            }
            if !((*cur).prefix).is_null() {
                if !dict.is_null() {
                    (*tmp).prefix = xmlDictLookup(dict, (*cur).prefix, -(1 as std::ffi::c_int));
                } else {
                    (*tmp).prefix = xmlStrdup((*cur).prefix);
                }
            }
            if !((*cur).c1).is_null() {
                (*tmp).c1 = xmlCopyDocElementContent(doc, (*cur).c1 as xmlElementContentPtr)
                    as *mut _xmlElementContent;
            }
            if !((*tmp).c1).is_null() {
                (*(*tmp).c1).parent = ret as *mut _xmlElementContent;
            }
            prev = tmp;
            cur = (*cur).c2 as xmlElementContentPtr;
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1088:1"]
pub unsafe extern "C" fn xmlCopyElementContent(
    mut cur: xmlElementContentPtr,
) -> xmlElementContentPtr {
    return xmlCopyDocElementContent(NULL as xmlDocPtr, cur);
}
#[no_mangle]
#[c2rust::src_loc = "1100:1"]
pub unsafe extern "C" fn xmlFreeDocElementContent(
    mut doc: xmlDocPtr,
    mut cur: xmlElementContentPtr,
) {
    let mut next: xmlElementContentPtr = 0 as *mut xmlElementContent;
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if !doc.is_null() {
        dict = (*doc).dict as xmlDictPtr;
    }
    while !cur.is_null() {
        next = (*cur).c2 as xmlElementContentPtr;
        match (*cur).type_0 as std::ffi::c_uint {
            1 | 2 | 3 | 4 => {}
            _ => {
                xmlErrValid(
                    NULL as xmlValidCtxtPtr,
                    XML_ERR_INTERNAL_ERROR,
                    b"Internal: ELEMENT content corrupted invalid type\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
                return;
            }
        }
        if !((*cur).c1).is_null() {
            xmlFreeDocElementContent(doc, (*cur).c1 as xmlElementContentPtr);
        }
        if !dict.is_null() {
            if !((*cur).name).is_null() && xmlDictOwns(dict, (*cur).name) == 0 {
                xmlFree.expect("non-null function pointer")(
                    (*cur).name as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            if !((*cur).prefix).is_null() && xmlDictOwns(dict, (*cur).prefix) == 0 {
                xmlFree.expect("non-null function pointer")(
                    (*cur).prefix as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
        } else {
            if !((*cur).name).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*cur).name as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            if !((*cur).prefix).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*cur).prefix as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
        }
        xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
        cur = next;
    }
}
#[no_mangle]
#[c2rust::src_loc = "1144:1"]
pub unsafe extern "C" fn xmlFreeElementContent(mut cur: xmlElementContentPtr) {
    xmlFreeDocElementContent(NULL as xmlDocPtr, cur);
}
#[c2rust::src_loc = "1158:1"]
unsafe extern "C" fn xmlDumpElementContent(
    mut buf: xmlBufferPtr,
    mut content: xmlElementContentPtr,
    mut glob: std::ffi::c_int,
) {
    if content.is_null() {
        return;
    }
    if glob != 0 {
        xmlBufferWriteChar(buf, b"(\0" as *const u8 as *const std::ffi::c_char);
    }
    match (*content).type_0 as std::ffi::c_uint {
        1 => {
            xmlBufferWriteChar(buf, b"#PCDATA\0" as *const u8 as *const std::ffi::c_char);
        }
        2 => {
            if !((*content).prefix).is_null() {
                xmlBufferWriteCHAR(buf, (*content).prefix);
                xmlBufferWriteChar(buf, b":\0" as *const u8 as *const std::ffi::c_char);
            }
            xmlBufferWriteCHAR(buf, (*content).name);
        }
        3 => {
            if !((*content).c1).is_null()
                && ((*(*content).c1).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                    || (*(*content).c1).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_SEQ as std::ffi::c_int as std::ffi::c_uint)
            {
                xmlDumpElementContent(
                    buf,
                    (*content).c1 as xmlElementContentPtr,
                    1 as std::ffi::c_int,
                );
            } else {
                xmlDumpElementContent(
                    buf,
                    (*content).c1 as xmlElementContentPtr,
                    0 as std::ffi::c_int,
                );
            }
            xmlBufferWriteChar(buf, b" , \0" as *const u8 as *const std::ffi::c_char);
            if !((*content).c2).is_null()
                && ((*(*content).c2).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                    || (*(*content).c2).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_SEQ as std::ffi::c_int as std::ffi::c_uint
                        && (*(*content).c2).ocur as std::ffi::c_uint
                            != XML_ELEMENT_CONTENT_ONCE as std::ffi::c_int as std::ffi::c_uint)
            {
                xmlDumpElementContent(
                    buf,
                    (*content).c2 as xmlElementContentPtr,
                    1 as std::ffi::c_int,
                );
            } else {
                xmlDumpElementContent(
                    buf,
                    (*content).c2 as xmlElementContentPtr,
                    0 as std::ffi::c_int,
                );
            }
        }
        4 => {
            if !((*content).c1).is_null()
                && ((*(*content).c1).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                    || (*(*content).c1).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_SEQ as std::ffi::c_int as std::ffi::c_uint)
            {
                xmlDumpElementContent(
                    buf,
                    (*content).c1 as xmlElementContentPtr,
                    1 as std::ffi::c_int,
                );
            } else {
                xmlDumpElementContent(
                    buf,
                    (*content).c1 as xmlElementContentPtr,
                    0 as std::ffi::c_int,
                );
            }
            xmlBufferWriteChar(buf, b" | \0" as *const u8 as *const std::ffi::c_char);
            if !((*content).c2).is_null()
                && ((*(*content).c2).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_SEQ as std::ffi::c_int as std::ffi::c_uint
                    || (*(*content).c2).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                        && (*(*content).c2).ocur as std::ffi::c_uint
                            != XML_ELEMENT_CONTENT_ONCE as std::ffi::c_int as std::ffi::c_uint)
            {
                xmlDumpElementContent(
                    buf,
                    (*content).c2 as xmlElementContentPtr,
                    1 as std::ffi::c_int,
                );
            } else {
                xmlDumpElementContent(
                    buf,
                    (*content).c2 as xmlElementContentPtr,
                    0 as std::ffi::c_int,
                );
            }
        }
        _ => {
            xmlErrValid(
                NULL as xmlValidCtxtPtr,
                XML_ERR_INTERNAL_ERROR,
                b"Internal: ELEMENT content corrupted invalid type\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const std::ffi::c_char,
            );
        }
    }
    if glob != 0 {
        xmlBufferWriteChar(buf, b")\0" as *const u8 as *const std::ffi::c_char);
    }
    match (*content).ocur as std::ffi::c_uint {
        2 => {
            xmlBufferWriteChar(buf, b"?\0" as *const u8 as *const std::ffi::c_char);
        }
        3 => {
            xmlBufferWriteChar(buf, b"*\0" as *const u8 as *const std::ffi::c_char);
        }
        4 => {
            xmlBufferWriteChar(buf, b"+\0" as *const u8 as *const std::ffi::c_char);
        }
        1 | _ => {}
    };
}
#[no_mangle]
#[c2rust::src_loc = "1236:1"]
pub unsafe extern "C" fn xmlSprintfElementContent(
    mut buf: *mut std::ffi::c_char,
    mut content: xmlElementContentPtr,
    mut englob: std::ffi::c_int,
) {
}
#[no_mangle]
#[c2rust::src_loc = "1253:1"]
pub unsafe extern "C" fn xmlSnprintfElementContent(
    mut buf: *mut std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut content: xmlElementContentPtr,
    mut englob: std::ffi::c_int,
) {
    let mut len: std::ffi::c_int = 0;
    if content.is_null() {
        return;
    }
    len = strlen(buf) as std::ffi::c_int;
    if size - len < 50 as std::ffi::c_int {
        if size - len > 4 as std::ffi::c_int
            && *buf.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int != '.' as i32
        {
            strcat(buf, b" ...\0" as *const u8 as *const std::ffi::c_char);
        }
        return;
    }
    if englob != 0 {
        strcat(buf, b"(\0" as *const u8 as *const std::ffi::c_char);
    }
    match (*content).type_0 as std::ffi::c_uint {
        1 => {
            strcat(buf, b"#PCDATA\0" as *const u8 as *const std::ffi::c_char);
        }
        2 => {
            let mut qnameLen: std::ffi::c_int = xmlStrlen((*content).name);
            if !((*content).prefix).is_null() {
                qnameLen += xmlStrlen((*content).prefix) + 1 as std::ffi::c_int;
            }
            if size - len < qnameLen + 10 as std::ffi::c_int {
                strcat(buf, b" ...\0" as *const u8 as *const std::ffi::c_char);
                return;
            }
            if !((*content).prefix).is_null() {
                strcat(buf, (*content).prefix as *mut std::ffi::c_char);
                strcat(buf, b":\0" as *const u8 as *const std::ffi::c_char);
            }
            if !((*content).name).is_null() {
                strcat(buf, (*content).name as *mut std::ffi::c_char);
            }
        }
        3 => {
            if (*(*content).c1).type_0 as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                || (*(*content).c1).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_SEQ as std::ffi::c_int as std::ffi::c_uint
            {
                xmlSnprintfElementContent(
                    buf,
                    size,
                    (*content).c1 as xmlElementContentPtr,
                    1 as std::ffi::c_int,
                );
            } else {
                xmlSnprintfElementContent(
                    buf,
                    size,
                    (*content).c1 as xmlElementContentPtr,
                    0 as std::ffi::c_int,
                );
            }
            len = strlen(buf) as std::ffi::c_int;
            if size - len < 50 as std::ffi::c_int {
                if size - len > 4 as std::ffi::c_int
                    && *buf.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                        != '.' as i32
                {
                    strcat(buf, b" ...\0" as *const u8 as *const std::ffi::c_char);
                }
                return;
            }
            strcat(buf, b" , \0" as *const u8 as *const std::ffi::c_char);
            if ((*(*content).c2).type_0 as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                || (*(*content).c2).ocur as std::ffi::c_uint
                    != XML_ELEMENT_CONTENT_ONCE as std::ffi::c_int as std::ffi::c_uint)
                && (*(*content).c2).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int as std::ffi::c_uint
            {
                xmlSnprintfElementContent(
                    buf,
                    size,
                    (*content).c2 as xmlElementContentPtr,
                    1 as std::ffi::c_int,
                );
            } else {
                xmlSnprintfElementContent(
                    buf,
                    size,
                    (*content).c2 as xmlElementContentPtr,
                    0 as std::ffi::c_int,
                );
            }
        }
        4 => {
            if (*(*content).c1).type_0 as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                || (*(*content).c1).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_SEQ as std::ffi::c_int as std::ffi::c_uint
            {
                xmlSnprintfElementContent(
                    buf,
                    size,
                    (*content).c1 as xmlElementContentPtr,
                    1 as std::ffi::c_int,
                );
            } else {
                xmlSnprintfElementContent(
                    buf,
                    size,
                    (*content).c1 as xmlElementContentPtr,
                    0 as std::ffi::c_int,
                );
            }
            len = strlen(buf) as std::ffi::c_int;
            if size - len < 50 as std::ffi::c_int {
                if size - len > 4 as std::ffi::c_int
                    && *buf.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                        != '.' as i32
                {
                    strcat(buf, b" ...\0" as *const u8 as *const std::ffi::c_char);
                }
                return;
            }
            strcat(buf, b" | \0" as *const u8 as *const std::ffi::c_char);
            if ((*(*content).c2).type_0 as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_SEQ as std::ffi::c_int as std::ffi::c_uint
                || (*(*content).c2).ocur as std::ffi::c_uint
                    != XML_ELEMENT_CONTENT_ONCE as std::ffi::c_int as std::ffi::c_uint)
                && (*(*content).c2).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int as std::ffi::c_uint
            {
                xmlSnprintfElementContent(
                    buf,
                    size,
                    (*content).c2 as xmlElementContentPtr,
                    1 as std::ffi::c_int,
                );
            } else {
                xmlSnprintfElementContent(
                    buf,
                    size,
                    (*content).c2 as xmlElementContentPtr,
                    0 as std::ffi::c_int,
                );
            }
        }
        _ => {}
    }
    if (size as size_t).wrapping_sub(strlen(buf)) <= 2 as size_t {
        return;
    }
    if englob != 0 {
        strcat(buf, b")\0" as *const u8 as *const std::ffi::c_char);
    }
    match (*content).ocur as std::ffi::c_uint {
        2 => {
            strcat(buf, b"?\0" as *const u8 as *const std::ffi::c_char);
        }
        3 => {
            strcat(buf, b"*\0" as *const u8 as *const std::ffi::c_char);
        }
        4 => {
            strcat(buf, b"+\0" as *const u8 as *const std::ffi::c_char);
        }
        1 | _ => {}
    };
}
#[c2rust::src_loc = "1357:1"]
unsafe extern "C" fn xmlFreeElement(mut elem: xmlElementPtr) {
    if elem.is_null() {
        return;
    }
    xmlUnlinkNode(elem as xmlNodePtr);
    xmlFreeDocElementContent((*elem).doc as xmlDocPtr, (*elem).content);
    if !((*elem).name).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*elem).name as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
    if !((*elem).prefix).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*elem).prefix as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
    if !((*elem).contModel).is_null() {
        xmlRegFreeRegexp((*elem).contModel);
    }
    xmlFree.expect("non-null function pointer")(elem as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "1386:1"]
pub unsafe extern "C" fn xmlAddElementDecl(
    mut ctxt: xmlValidCtxtPtr,
    mut dtd: xmlDtdPtr,
    mut name: *const xmlChar,
    mut type_0: xmlElementTypeVal,
    mut content: xmlElementContentPtr,
) -> xmlElementPtr {
    let mut ret: xmlElementPtr = 0 as *mut xmlElement;
    let mut table: xmlElementTablePtr = 0 as *mut xmlElementTable;
    let mut oldAttributes: xmlAttributePtr = NULL as xmlAttributePtr;
    let mut ns: *mut xmlChar = 0 as *mut xmlChar;
    let mut uqname: *mut xmlChar = 0 as *mut xmlChar;
    if dtd.is_null() {
        return 0 as xmlElementPtr;
    }
    if name.is_null() {
        return 0 as xmlElementPtr;
    }
    match type_0 as std::ffi::c_uint {
        1 => {
            if !content.is_null() {
                xmlErrValid(
                    ctxt,
                    XML_ERR_INTERNAL_ERROR,
                    b"xmlAddElementDecl: content != NULL for EMPTY\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
                return 0 as xmlElementPtr;
            }
        }
        2 => {
            if !content.is_null() {
                xmlErrValid(
                    ctxt,
                    XML_ERR_INTERNAL_ERROR,
                    b"xmlAddElementDecl: content != NULL for ANY\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
                return 0 as xmlElementPtr;
            }
        }
        3 => {
            if content.is_null() {
                xmlErrValid(
                    ctxt,
                    XML_ERR_INTERNAL_ERROR,
                    b"xmlAddElementDecl: content == NULL for MIXED\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
                return 0 as xmlElementPtr;
            }
        }
        4 => {
            if content.is_null() {
                xmlErrValid(
                    ctxt,
                    XML_ERR_INTERNAL_ERROR,
                    b"xmlAddElementDecl: content == NULL for ELEMENT\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
                return 0 as xmlElementPtr;
            }
        }
        _ => {
            xmlErrValid(
                ctxt,
                XML_ERR_INTERNAL_ERROR,
                b"Internal: ELEMENT decl corrupted invalid type\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const std::ffi::c_char,
            );
            return 0 as xmlElementPtr;
        }
    }
    uqname = xmlSplitQName2(name, &mut ns);
    if !uqname.is_null() {
        name = uqname;
    }
    table = (*dtd).elements as xmlElementTablePtr;
    if table.is_null() {
        let mut dict: xmlDictPtr = NULL as xmlDictPtr;
        if !((*dtd).doc).is_null() {
            dict = (*(*dtd).doc).dict as xmlDictPtr;
        }
        table = xmlHashCreateDict(0 as std::ffi::c_int, dict) as xmlElementTablePtr;
        (*dtd).elements = table as *mut std::ffi::c_void;
    }
    if table.is_null() {
        xmlVErrMemory(
            ctxt,
            b"xmlAddElementDecl: Table creation failed!\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        if !uqname.is_null() {
            xmlFree.expect("non-null function pointer")(uqname as *mut std::ffi::c_void);
        }
        if !ns.is_null() {
            xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
        }
        return 0 as xmlElementPtr;
    }
    if !((*dtd).doc).is_null() && !((*(*dtd).doc).intSubset).is_null() {
        ret = xmlHashLookup2(
            (*(*(*dtd).doc).intSubset).elements as xmlHashTablePtr,
            name,
            ns,
        ) as xmlElementPtr;
        if !ret.is_null()
            && (*ret).etype as std::ffi::c_uint
                == XML_ELEMENT_TYPE_UNDEFINED as std::ffi::c_int as std::ffi::c_uint
        {
            oldAttributes = (*ret).attributes;
            (*ret).attributes = NULL as xmlAttributePtr;
            xmlHashRemoveEntry2(
                (*(*(*dtd).doc).intSubset).elements as xmlHashTablePtr,
                name,
                ns,
                ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(
                    NULL as libc::intptr_t,
                ),
            );
            xmlFreeElement(ret);
        }
    }
    ret = xmlHashLookup2(table as xmlHashTablePtr, name, ns) as xmlElementPtr;
    if !ret.is_null() {
        if (*ret).etype as std::ffi::c_uint
            != XML_ELEMENT_TYPE_UNDEFINED as std::ffi::c_int as std::ffi::c_uint
        {
            xmlErrValidNode(
                ctxt,
                dtd as xmlNodePtr,
                XML_DTD_ELEM_REDEFINED,
                b"Redefinition of element %s\n\0" as *const u8 as *const std::ffi::c_char,
                name,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            if !uqname.is_null() {
                xmlFree.expect("non-null function pointer")(uqname as *mut std::ffi::c_void);
            }
            if !ns.is_null() {
                xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
            }
            return 0 as xmlElementPtr;
        }
        if !ns.is_null() {
            xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
            ns = NULL as *mut xmlChar;
        }
    } else {
        ret = xmlMalloc.expect("non-null function pointer")(
            ::core::mem::size_of::<xmlElement>() as size_t
        ) as xmlElementPtr;
        if ret.is_null() {
            xmlVErrMemory(
                ctxt,
                b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
            );
            if !uqname.is_null() {
                xmlFree.expect("non-null function pointer")(uqname as *mut std::ffi::c_void);
            }
            if !ns.is_null() {
                xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
            }
            return 0 as xmlElementPtr;
        }
        memset(
            ret as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlElement>() as size_t,
        );
        (*ret).type_0 = XML_ELEMENT_DECL;
        (*ret).name = xmlStrdup(name);
        if ((*ret).name).is_null() {
            xmlVErrMemory(
                ctxt,
                b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
            );
            if !uqname.is_null() {
                xmlFree.expect("non-null function pointer")(uqname as *mut std::ffi::c_void);
            }
            if !ns.is_null() {
                xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
            }
            xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
            return 0 as xmlElementPtr;
        }
        (*ret).prefix = ns;
        if xmlHashAddEntry2(
            table as xmlHashTablePtr,
            name,
            ns,
            ret as *mut std::ffi::c_void,
        ) != 0
        {
            xmlErrValidNode(
                ctxt,
                dtd as xmlNodePtr,
                XML_DTD_ELEM_REDEFINED,
                b"Redefinition of element %s\n\0" as *const u8 as *const std::ffi::c_char,
                name,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            xmlFreeElement(ret);
            if !uqname.is_null() {
                xmlFree.expect("non-null function pointer")(uqname as *mut std::ffi::c_void);
            }
            return 0 as xmlElementPtr;
        }
        (*ret).attributes = oldAttributes;
    }
    (*ret).etype = type_0;
    if !ctxt.is_null()
        && ((*ctxt).finishDtd == XML_CTXT_FINISH_DTD_0
            || (*ctxt).finishDtd == XML_CTXT_FINISH_DTD_1)
    {
        (*ret).content = content;
        if !content.is_null() {
            (*content).parent =
                1 as std::ffi::c_int as xmlElementContentPtr as *mut _xmlElementContent;
        }
    } else {
        (*ret).content = xmlCopyDocElementContent((*dtd).doc as xmlDocPtr, content);
    }
    (*ret).parent = dtd as *mut _xmlDtd;
    (*ret).doc = (*dtd).doc;
    if ((*dtd).last).is_null() {
        (*dtd).last = ret as xmlNodePtr as *mut _xmlNode;
        (*dtd).children = (*dtd).last;
    } else {
        (*(*dtd).last).next = ret as xmlNodePtr as *mut _xmlNode;
        (*ret).prev = (*dtd).last;
        (*dtd).last = ret as xmlNodePtr as *mut _xmlNode;
    }
    if !uqname.is_null() {
        xmlFree.expect("non-null function pointer")(uqname as *mut std::ffi::c_void);
    }
    return ret;
}
#[c2rust::src_loc = "1600:1"]
unsafe extern "C" fn xmlFreeElementTableEntry(
    mut elem: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    xmlFreeElement(elem as xmlElementPtr);
}
#[no_mangle]
#[c2rust::src_loc = "1611:1"]
pub unsafe extern "C" fn xmlFreeElementTable(mut table: xmlElementTablePtr) {
    xmlHashFree(
        table as xmlHashTablePtr,
        Some(
            xmlFreeElementTableEntry
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
}
#[c2rust::src_loc = "1625:1"]
unsafe extern "C" fn xmlCopyElement(
    mut payload: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) -> *mut std::ffi::c_void {
    let mut elem: xmlElementPtr = payload as xmlElementPtr;
    let mut cur: xmlElementPtr = 0 as *mut xmlElement;
    cur = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlElement>() as size_t
    ) as xmlElementPtr;
    if cur.is_null() {
        xmlVErrMemory(
            NULL as xmlValidCtxtPtr,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *mut std::ffi::c_void;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlElement>() as size_t,
    );
    (*cur).type_0 = XML_ELEMENT_DECL;
    (*cur).etype = (*elem).etype;
    if !((*elem).name).is_null() {
        (*cur).name = xmlStrdup((*elem).name);
    } else {
        (*cur).name = NULL as *const xmlChar;
    }
    if !((*elem).prefix).is_null() {
        (*cur).prefix = xmlStrdup((*elem).prefix);
    } else {
        (*cur).prefix = NULL as *const xmlChar;
    }
    (*cur).content = xmlCopyElementContent((*elem).content);
    (*cur).attributes = NULL as xmlAttributePtr;
    return cur as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "1660:1"]
pub unsafe extern "C" fn xmlCopyElementTable(mut table: xmlElementTablePtr) -> xmlElementTablePtr {
    return xmlHashCopy(
        table as xmlHashTablePtr,
        Some(
            xmlCopyElement
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                ) -> *mut std::ffi::c_void,
        ),
    ) as xmlElementTablePtr;
}
#[no_mangle]
#[c2rust::src_loc = "1675:1"]
pub unsafe extern "C" fn xmlDumpElementDecl(mut buf: xmlBufferPtr, mut elem: xmlElementPtr) {
    if buf.is_null() || elem.is_null() {
        return;
    }
    match (*elem).etype as std::ffi::c_uint {
        1 => {
            xmlBufferWriteChar(buf, b"<!ELEMENT \0" as *const u8 as *const std::ffi::c_char);
            if !((*elem).prefix).is_null() {
                xmlBufferWriteCHAR(buf, (*elem).prefix);
                xmlBufferWriteChar(buf, b":\0" as *const u8 as *const std::ffi::c_char);
            }
            xmlBufferWriteCHAR(buf, (*elem).name);
            xmlBufferWriteChar(buf, b" EMPTY>\n\0" as *const u8 as *const std::ffi::c_char);
        }
        2 => {
            xmlBufferWriteChar(buf, b"<!ELEMENT \0" as *const u8 as *const std::ffi::c_char);
            if !((*elem).prefix).is_null() {
                xmlBufferWriteCHAR(buf, (*elem).prefix);
                xmlBufferWriteChar(buf, b":\0" as *const u8 as *const std::ffi::c_char);
            }
            xmlBufferWriteCHAR(buf, (*elem).name);
            xmlBufferWriteChar(buf, b" ANY>\n\0" as *const u8 as *const std::ffi::c_char);
        }
        3 => {
            xmlBufferWriteChar(buf, b"<!ELEMENT \0" as *const u8 as *const std::ffi::c_char);
            if !((*elem).prefix).is_null() {
                xmlBufferWriteCHAR(buf, (*elem).prefix);
                xmlBufferWriteChar(buf, b":\0" as *const u8 as *const std::ffi::c_char);
            }
            xmlBufferWriteCHAR(buf, (*elem).name);
            xmlBufferWriteChar(buf, b" \0" as *const u8 as *const std::ffi::c_char);
            xmlDumpElementContent(buf, (*elem).content, 1 as std::ffi::c_int);
            xmlBufferWriteChar(buf, b">\n\0" as *const u8 as *const std::ffi::c_char);
        }
        4 => {
            xmlBufferWriteChar(buf, b"<!ELEMENT \0" as *const u8 as *const std::ffi::c_char);
            if !((*elem).prefix).is_null() {
                xmlBufferWriteCHAR(buf, (*elem).prefix);
                xmlBufferWriteChar(buf, b":\0" as *const u8 as *const std::ffi::c_char);
            }
            xmlBufferWriteCHAR(buf, (*elem).name);
            xmlBufferWriteChar(buf, b" \0" as *const u8 as *const std::ffi::c_char);
            xmlDumpElementContent(buf, (*elem).content, 1 as std::ffi::c_int);
            xmlBufferWriteChar(buf, b">\n\0" as *const u8 as *const std::ffi::c_char);
        }
        _ => {
            xmlErrValid(
                NULL as xmlValidCtxtPtr,
                XML_ERR_INTERNAL_ERROR,
                b"Internal: ELEMENT struct corrupted invalid type\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const std::ffi::c_char,
            );
        }
    };
}
#[c2rust::src_loc = "1735:1"]
unsafe extern "C" fn xmlDumpElementDeclScan(
    mut elem: *mut std::ffi::c_void,
    mut buf: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    xmlDumpElementDecl(buf as xmlBufferPtr, elem as xmlElementPtr);
}
#[no_mangle]
#[c2rust::src_loc = "1748:1"]
pub unsafe extern "C" fn xmlDumpElementTable(mut buf: xmlBufferPtr, mut table: xmlElementTablePtr) {
    if buf.is_null() || table.is_null() {
        return;
    }
    xmlHashScan(
        table as xmlHashTablePtr,
        Some(
            xmlDumpElementDeclScan
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                ) -> (),
        ),
        buf as *mut std::ffi::c_void,
    );
}
#[no_mangle]
#[c2rust::src_loc = "1765:1"]
pub unsafe extern "C" fn xmlCreateEnumeration(mut name: *const xmlChar) -> xmlEnumerationPtr {
    let mut ret: xmlEnumerationPtr = 0 as *mut xmlEnumeration;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlEnumeration>() as size_t
    ) as xmlEnumerationPtr;
    if ret.is_null() {
        xmlVErrMemory(
            NULL as xmlValidCtxtPtr,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlEnumerationPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlEnumeration>() as size_t,
    );
    if !name.is_null() {
        (*ret).name = xmlStrdup(name);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1787:1"]
pub unsafe extern "C" fn xmlFreeEnumeration(mut cur: xmlEnumerationPtr) {
    if cur.is_null() {
        return;
    }
    if !((*cur).next).is_null() {
        xmlFreeEnumeration((*cur).next as xmlEnumerationPtr);
    }
    if !((*cur).name).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*cur).name as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
    xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "1807:1"]
pub unsafe extern "C" fn xmlCopyEnumeration(mut cur: xmlEnumerationPtr) -> xmlEnumerationPtr {
    let mut ret: xmlEnumerationPtr = 0 as *mut xmlEnumeration;
    if cur.is_null() {
        return 0 as xmlEnumerationPtr;
    }
    ret = xmlCreateEnumeration((*cur).name as *mut xmlChar);
    if ret.is_null() {
        return 0 as xmlEnumerationPtr;
    }
    if !((*cur).next).is_null() {
        (*ret).next = xmlCopyEnumeration((*cur).next as xmlEnumerationPtr) as *mut _xmlEnumeration;
    } else {
        (*ret).next = NULL as *mut _xmlEnumeration;
    }
    return ret;
}
#[c2rust::src_loc = "1830:1"]
unsafe extern "C" fn xmlDumpEnumeration(mut buf: xmlBufferPtr, mut cur: xmlEnumerationPtr) {
    if buf.is_null() || cur.is_null() {
        return;
    }
    xmlBufferWriteCHAR(buf, (*cur).name);
    if ((*cur).next).is_null() {
        xmlBufferWriteChar(buf, b")\0" as *const u8 as *const std::ffi::c_char);
    } else {
        xmlBufferWriteChar(buf, b" | \0" as *const u8 as *const std::ffi::c_char);
        xmlDumpEnumeration(buf, (*cur).next as xmlEnumerationPtr);
    };
}
#[c2rust::src_loc = "1857:1"]
unsafe extern "C" fn xmlScanIDAttributeDecl(
    mut ctxt: xmlValidCtxtPtr,
    mut elem: xmlElementPtr,
    mut err: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: xmlAttributePtr = 0 as *mut xmlAttribute;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if elem.is_null() {
        return 0 as std::ffi::c_int;
    }
    cur = (*elem).attributes;
    while !cur.is_null() {
        if (*cur).atype as std::ffi::c_uint
            == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
        {
            ret += 1;
            if ret > 1 as std::ffi::c_int && err != 0 {
                xmlErrValidNode(
                    ctxt,
                    elem as xmlNodePtr,
                    XML_DTD_MULTIPLE_ID,
                    b"Element %s has too many ID attributes defined : %s\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*elem).name,
                    (*cur).name,
                    NULL as *const xmlChar,
                );
            }
        }
        cur = (*cur).nexth as xmlAttributePtr;
    }
    return ret;
}
#[c2rust::src_loc = "1884:1"]
unsafe extern "C" fn xmlFreeAttribute(mut attr: xmlAttributePtr) {
    let mut dict: xmlDictPtr = 0 as *mut xmlDict;
    if attr.is_null() {
        return;
    }
    if !((*attr).doc).is_null() {
        dict = (*(*attr).doc).dict as xmlDictPtr;
    } else {
        dict = NULL as xmlDictPtr;
    }
    xmlUnlinkNode(attr as xmlNodePtr);
    if !((*attr).tree).is_null() {
        xmlFreeEnumeration((*attr).tree);
    }
    if !dict.is_null() {
        if !((*attr).elem).is_null() && xmlDictOwns(dict, (*attr).elem) == 0 {
            xmlFree.expect("non-null function pointer")(
                (*attr).elem as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        if !((*attr).name).is_null() && xmlDictOwns(dict, (*attr).name) == 0 {
            xmlFree.expect("non-null function pointer")(
                (*attr).name as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        if !((*attr).prefix).is_null() && xmlDictOwns(dict, (*attr).prefix) == 0 {
            xmlFree.expect("non-null function pointer")(
                (*attr).prefix as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        if !((*attr).defaultValue).is_null() && xmlDictOwns(dict, (*attr).defaultValue) == 0 {
            xmlFree.expect("non-null function pointer")(
                (*attr).defaultValue as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
    } else {
        if !((*attr).elem).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*attr).elem as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        if !((*attr).name).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*attr).name as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        if !((*attr).defaultValue).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*attr).defaultValue as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        if !((*attr).prefix).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*attr).prefix as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
    }
    xmlFree.expect("non-null function pointer")(attr as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "1937:1"]
pub unsafe extern "C" fn xmlAddAttributeDecl(
    mut ctxt: xmlValidCtxtPtr,
    mut dtd: xmlDtdPtr,
    mut elem: *const xmlChar,
    mut name: *const xmlChar,
    mut ns: *const xmlChar,
    mut type_0: xmlAttributeType,
    mut def: xmlAttributeDefault,
    mut defaultValue: *const xmlChar,
    mut tree: xmlEnumerationPtr,
) -> xmlAttributePtr {
    let mut ret: xmlAttributePtr = 0 as *mut xmlAttribute;
    let mut table: xmlAttributeTablePtr = 0 as *mut xmlAttributeTable;
    let mut elemDef: xmlElementPtr = 0 as *mut xmlElement;
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if dtd.is_null() {
        xmlFreeEnumeration(tree);
        return 0 as xmlAttributePtr;
    }
    if name.is_null() {
        xmlFreeEnumeration(tree);
        return 0 as xmlAttributePtr;
    }
    if elem.is_null() {
        xmlFreeEnumeration(tree);
        return 0 as xmlAttributePtr;
    }
    if !((*dtd).doc).is_null() {
        dict = (*(*dtd).doc).dict as xmlDictPtr;
    }
    match type_0 as std::ffi::c_uint {
        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => {}
        _ => {
            xmlErrValid(
                ctxt,
                XML_ERR_INTERNAL_ERROR,
                b"Internal: ATTRIBUTE struct corrupted invalid type\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const std::ffi::c_char,
            );
            xmlFreeEnumeration(tree);
            return 0 as xmlAttributePtr;
        }
    }
    if !defaultValue.is_null()
        && xmlValidateAttributeValueInternal((*dtd).doc as xmlDocPtr, type_0, defaultValue) == 0
    {
        xmlErrValidNode(
            ctxt,
            dtd as xmlNodePtr,
            XML_DTD_ATTRIBUTE_DEFAULT,
            b"Attribute %s of %s: invalid default value\n\0" as *const u8
                as *const std::ffi::c_char,
            elem,
            name,
            defaultValue,
        );
        defaultValue = NULL as *const xmlChar;
        if !ctxt.is_null() {
            (*ctxt).valid = 0 as std::ffi::c_int;
        }
    }
    if !((*dtd).doc).is_null()
        && (*(*dtd).doc).extSubset == dtd
        && !((*(*dtd).doc).intSubset).is_null()
        && !((*(*(*dtd).doc).intSubset).attributes).is_null()
    {
        ret = xmlHashLookup3(
            (*(*(*dtd).doc).intSubset).attributes as xmlHashTablePtr,
            name,
            ns,
            elem,
        ) as xmlAttributePtr;
        if !ret.is_null() {
            xmlFreeEnumeration(tree);
            return 0 as xmlAttributePtr;
        }
    }
    table = (*dtd).attributes as xmlAttributeTablePtr;
    if table.is_null() {
        table = xmlHashCreateDict(0 as std::ffi::c_int, dict) as xmlAttributeTablePtr;
        (*dtd).attributes = table as *mut std::ffi::c_void;
    }
    if table.is_null() {
        xmlVErrMemory(
            ctxt,
            b"xmlAddAttributeDecl: Table creation failed!\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        xmlFreeEnumeration(tree);
        return 0 as xmlAttributePtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlAttribute>() as size_t
    ) as xmlAttributePtr;
    if ret.is_null() {
        xmlVErrMemory(
            ctxt,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlFreeEnumeration(tree);
        return 0 as xmlAttributePtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlAttribute>() as size_t,
    );
    (*ret).type_0 = XML_ATTRIBUTE_DECL;
    (*ret).atype = type_0;
    (*ret).doc = (*dtd).doc as *mut _xmlDoc;
    if !dict.is_null() {
        (*ret).name = xmlDictLookup(dict, name, -(1 as std::ffi::c_int));
        (*ret).prefix = xmlDictLookup(dict, ns, -(1 as std::ffi::c_int));
        (*ret).elem = xmlDictLookup(dict, elem, -(1 as std::ffi::c_int));
    } else {
        (*ret).name = xmlStrdup(name);
        (*ret).prefix = xmlStrdup(ns);
        (*ret).elem = xmlStrdup(elem);
    }
    (*ret).def = def;
    (*ret).tree = tree;
    if !defaultValue.is_null() {
        if !dict.is_null() {
            (*ret).defaultValue = xmlDictLookup(dict, defaultValue, -(1 as std::ffi::c_int));
        } else {
            (*ret).defaultValue = xmlStrdup(defaultValue);
        }
    }
    if xmlHashAddEntry3(
        table as xmlHashTablePtr,
        (*ret).name,
        (*ret).prefix,
        (*ret).elem,
        ret as *mut std::ffi::c_void,
    ) < 0 as std::ffi::c_int
    {
        xmlErrValidWarning(
            ctxt,
            dtd as xmlNodePtr,
            XML_DTD_ATTRIBUTE_REDEFINED,
            b"Attribute %s of element %s: already defined\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            elem,
            NULL as *const xmlChar,
        );
        xmlFreeAttribute(ret);
        return 0 as xmlAttributePtr;
    }
    elemDef = xmlGetDtdElementDesc2(dtd, elem, 1 as std::ffi::c_int);
    if !elemDef.is_null() {
        if type_0 as std::ffi::c_uint == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
            && xmlScanIDAttributeDecl(NULL as xmlValidCtxtPtr, elemDef, 1 as std::ffi::c_int)
                != 0 as std::ffi::c_int
        {
            xmlErrValidNode(
                ctxt,
                dtd as xmlNodePtr,
                XML_DTD_MULTIPLE_ID,
                b"Element %s has too may ID attributes defined : %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                elem,
                name,
                NULL as *const xmlChar,
            );
            if !ctxt.is_null() {
                (*ctxt).valid = 0 as std::ffi::c_int;
            }
        }
        if xmlStrEqual(
            (*ret).name,
            b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
            || !((*ret).prefix).is_null()
                && xmlStrEqual(
                    (*ret).prefix,
                    b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
        {
            (*ret).nexth = (*elemDef).attributes as *mut _xmlAttribute;
            (*elemDef).attributes = ret;
        } else {
            let mut tmp: xmlAttributePtr = (*elemDef).attributes;
            while !tmp.is_null()
                && (xmlStrEqual(
                    (*tmp).name,
                    b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                    || !((*ret).prefix).is_null()
                        && xmlStrEqual(
                            (*ret).prefix,
                            b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0)
            {
                if ((*tmp).nexth).is_null() {
                    break;
                }
                tmp = (*tmp).nexth as xmlAttributePtr;
            }
            if !tmp.is_null() {
                (*ret).nexth = (*tmp).nexth;
                (*tmp).nexth = ret as *mut _xmlAttribute;
            } else {
                (*ret).nexth = (*elemDef).attributes as *mut _xmlAttribute;
                (*elemDef).attributes = ret;
            }
        }
    }
    (*ret).parent = dtd as *mut _xmlDtd;
    if ((*dtd).last).is_null() {
        (*dtd).last = ret as xmlNodePtr as *mut _xmlNode;
        (*dtd).children = (*dtd).last;
    } else {
        (*(*dtd).last).next = ret as xmlNodePtr as *mut _xmlNode;
        (*ret).prev = (*dtd).last;
        (*dtd).last = ret as xmlNodePtr as *mut _xmlNode;
    }
    return ret;
}
#[c2rust::src_loc = "2152:1"]
unsafe extern "C" fn xmlFreeAttributeTableEntry(
    mut attr: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    xmlFreeAttribute(attr as xmlAttributePtr);
}
#[no_mangle]
#[c2rust::src_loc = "2163:1"]
pub unsafe extern "C" fn xmlFreeAttributeTable(mut table: xmlAttributeTablePtr) {
    xmlHashFree(
        table as xmlHashTablePtr,
        Some(
            xmlFreeAttributeTableEntry
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
}
#[c2rust::src_loc = "2177:1"]
unsafe extern "C" fn xmlCopyAttribute(
    mut payload: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) -> *mut std::ffi::c_void {
    let mut attr: xmlAttributePtr = payload as xmlAttributePtr;
    let mut cur: xmlAttributePtr = 0 as *mut xmlAttribute;
    cur = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlAttribute>() as size_t
    ) as xmlAttributePtr;
    if cur.is_null() {
        xmlVErrMemory(
            NULL as xmlValidCtxtPtr,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *mut std::ffi::c_void;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlAttribute>() as size_t,
    );
    (*cur).type_0 = XML_ATTRIBUTE_DECL;
    (*cur).atype = (*attr).atype;
    (*cur).def = (*attr).def;
    (*cur).tree = xmlCopyEnumeration((*attr).tree);
    if !((*attr).elem).is_null() {
        (*cur).elem = xmlStrdup((*attr).elem);
    }
    if !((*attr).name).is_null() {
        (*cur).name = xmlStrdup((*attr).name);
    }
    if !((*attr).prefix).is_null() {
        (*cur).prefix = xmlStrdup((*attr).prefix);
    }
    if !((*attr).defaultValue).is_null() {
        (*cur).defaultValue = xmlStrdup((*attr).defaultValue);
    }
    return cur as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "2211:1"]
pub unsafe extern "C" fn xmlCopyAttributeTable(
    mut table: xmlAttributeTablePtr,
) -> xmlAttributeTablePtr {
    return xmlHashCopy(
        table as xmlHashTablePtr,
        Some(
            xmlCopyAttribute
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                ) -> *mut std::ffi::c_void,
        ),
    ) as xmlAttributeTablePtr;
}
#[no_mangle]
#[c2rust::src_loc = "2226:1"]
pub unsafe extern "C" fn xmlDumpAttributeDecl(mut buf: xmlBufferPtr, mut attr: xmlAttributePtr) {
    if buf.is_null() || attr.is_null() {
        return;
    }
    xmlBufferWriteChar(buf, b"<!ATTLIST \0" as *const u8 as *const std::ffi::c_char);
    xmlBufferWriteCHAR(buf, (*attr).elem);
    xmlBufferWriteChar(buf, b" \0" as *const u8 as *const std::ffi::c_char);
    if !((*attr).prefix).is_null() {
        xmlBufferWriteCHAR(buf, (*attr).prefix);
        xmlBufferWriteChar(buf, b":\0" as *const u8 as *const std::ffi::c_char);
    }
    xmlBufferWriteCHAR(buf, (*attr).name);
    match (*attr).atype as std::ffi::c_uint {
        1 => {
            xmlBufferWriteChar(buf, b" CDATA\0" as *const u8 as *const std::ffi::c_char);
        }
        2 => {
            xmlBufferWriteChar(buf, b" ID\0" as *const u8 as *const std::ffi::c_char);
        }
        3 => {
            xmlBufferWriteChar(buf, b" IDREF\0" as *const u8 as *const std::ffi::c_char);
        }
        4 => {
            xmlBufferWriteChar(buf, b" IDREFS\0" as *const u8 as *const std::ffi::c_char);
        }
        5 => {
            xmlBufferWriteChar(buf, b" ENTITY\0" as *const u8 as *const std::ffi::c_char);
        }
        6 => {
            xmlBufferWriteChar(buf, b" ENTITIES\0" as *const u8 as *const std::ffi::c_char);
        }
        7 => {
            xmlBufferWriteChar(buf, b" NMTOKEN\0" as *const u8 as *const std::ffi::c_char);
        }
        8 => {
            xmlBufferWriteChar(buf, b" NMTOKENS\0" as *const u8 as *const std::ffi::c_char);
        }
        9 => {
            xmlBufferWriteChar(buf, b" (\0" as *const u8 as *const std::ffi::c_char);
            xmlDumpEnumeration(buf, (*attr).tree);
        }
        10 => {
            xmlBufferWriteChar(
                buf,
                b" NOTATION (\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlDumpEnumeration(buf, (*attr).tree);
        }
        _ => {
            xmlErrValid(
                NULL as xmlValidCtxtPtr,
                XML_ERR_INTERNAL_ERROR,
                b"Internal: ATTRIBUTE struct corrupted invalid type\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const std::ffi::c_char,
            );
        }
    }
    match (*attr).def as std::ffi::c_uint {
        1 => {}
        2 => {
            xmlBufferWriteChar(buf, b" #REQUIRED\0" as *const u8 as *const std::ffi::c_char);
        }
        3 => {
            xmlBufferWriteChar(buf, b" #IMPLIED\0" as *const u8 as *const std::ffi::c_char);
        }
        4 => {
            xmlBufferWriteChar(buf, b" #FIXED\0" as *const u8 as *const std::ffi::c_char);
        }
        _ => {
            xmlErrValid(
                NULL as xmlValidCtxtPtr,
                XML_ERR_INTERNAL_ERROR,
                b"Internal: ATTRIBUTE struct corrupted invalid def\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const std::ffi::c_char,
            );
        }
    }
    if !((*attr).defaultValue).is_null() {
        xmlBufferWriteChar(buf, b" \0" as *const u8 as *const std::ffi::c_char);
        xmlBufferWriteQuotedString(buf, (*attr).defaultValue);
    }
    xmlBufferWriteChar(buf, b">\n\0" as *const u8 as *const std::ffi::c_char);
}
#[c2rust::src_loc = "2307:1"]
unsafe extern "C" fn xmlDumpAttributeDeclScan(
    mut attr: *mut std::ffi::c_void,
    mut buf: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    xmlDumpAttributeDecl(buf as xmlBufferPtr, attr as xmlAttributePtr);
}
#[no_mangle]
#[c2rust::src_loc = "2320:1"]
pub unsafe extern "C" fn xmlDumpAttributeTable(
    mut buf: xmlBufferPtr,
    mut table: xmlAttributeTablePtr,
) {
    if buf.is_null() || table.is_null() {
        return;
    }
    xmlHashScan(
        table as xmlHashTablePtr,
        Some(
            xmlDumpAttributeDeclScan
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                ) -> (),
        ),
        buf as *mut std::ffi::c_void,
    );
}
#[c2rust::src_loc = "2339:1"]
unsafe extern "C" fn xmlFreeNotation(mut nota: xmlNotationPtr) {
    if nota.is_null() {
        return;
    }
    if !((*nota).name).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*nota).name as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
    if !((*nota).PublicID).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*nota).PublicID as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
    if !((*nota).SystemID).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*nota).SystemID as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
    xmlFree.expect("non-null function pointer")(nota as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "2364:1"]
pub unsafe extern "C" fn xmlAddNotationDecl(
    mut ctxt: xmlValidCtxtPtr,
    mut dtd: xmlDtdPtr,
    mut name: *const xmlChar,
    mut PublicID: *const xmlChar,
    mut SystemID: *const xmlChar,
) -> xmlNotationPtr {
    let mut ret: xmlNotationPtr = 0 as *mut xmlNotation;
    let mut table: xmlNotationTablePtr = 0 as *mut xmlNotationTable;
    if dtd.is_null() {
        return 0 as xmlNotationPtr;
    }
    if name.is_null() {
        return 0 as xmlNotationPtr;
    }
    if PublicID.is_null() && SystemID.is_null() {
        return 0 as xmlNotationPtr;
    }
    table = (*dtd).notations as xmlNotationTablePtr;
    if table.is_null() {
        let mut dict: xmlDictPtr = NULL as xmlDictPtr;
        if !((*dtd).doc).is_null() {
            dict = (*(*dtd).doc).dict as xmlDictPtr;
        }
        table = xmlHashCreateDict(0 as std::ffi::c_int, dict) as xmlNotationTablePtr;
        (*dtd).notations = table as *mut std::ffi::c_void;
    }
    if table.is_null() {
        xmlVErrMemory(
            ctxt,
            b"xmlAddNotationDecl: Table creation failed!\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        return 0 as xmlNotationPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlNotation>() as size_t
    ) as xmlNotationPtr;
    if ret.is_null() {
        xmlVErrMemory(
            ctxt,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlNotationPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNotation>() as size_t,
    );
    (*ret).name = xmlStrdup(name);
    if !SystemID.is_null() {
        (*ret).SystemID = xmlStrdup(SystemID);
    }
    if !PublicID.is_null() {
        (*ret).PublicID = xmlStrdup(PublicID);
    }
    if xmlHashAddEntry(table as xmlHashTablePtr, name, ret as *mut std::ffi::c_void) != 0 {
        xmlErrValid(
            NULL as xmlValidCtxtPtr,
            XML_DTD_NOTATION_REDEFINED,
            b"xmlAddNotationDecl: %s already defined\n\0" as *const u8 as *const std::ffi::c_char,
            name as *const std::ffi::c_char,
        );
        xmlFreeNotation(ret);
        return 0 as xmlNotationPtr;
    }
    return ret;
}
#[c2rust::src_loc = "2430:1"]
unsafe extern "C" fn xmlFreeNotationTableEntry(
    mut nota: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    xmlFreeNotation(nota as xmlNotationPtr);
}
#[no_mangle]
#[c2rust::src_loc = "2441:1"]
pub unsafe extern "C" fn xmlFreeNotationTable(mut table: xmlNotationTablePtr) {
    xmlHashFree(
        table as xmlHashTablePtr,
        Some(
            xmlFreeNotationTableEntry
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
}
#[c2rust::src_loc = "2455:1"]
unsafe extern "C" fn xmlCopyNotation(
    mut payload: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) -> *mut std::ffi::c_void {
    let mut nota: xmlNotationPtr = payload as xmlNotationPtr;
    let mut cur: xmlNotationPtr = 0 as *mut xmlNotation;
    cur = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlNotation>() as size_t
    ) as xmlNotationPtr;
    if cur.is_null() {
        xmlVErrMemory(
            NULL as xmlValidCtxtPtr,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *mut std::ffi::c_void;
    }
    if !((*nota).name).is_null() {
        (*cur).name = xmlStrdup((*nota).name);
    } else {
        (*cur).name = NULL as *const xmlChar;
    }
    if !((*nota).PublicID).is_null() {
        (*cur).PublicID = xmlStrdup((*nota).PublicID);
    } else {
        (*cur).PublicID = NULL as *const xmlChar;
    }
    if !((*nota).SystemID).is_null() {
        (*cur).SystemID = xmlStrdup((*nota).SystemID);
    } else {
        (*cur).SystemID = NULL as *const xmlChar;
    }
    return cur as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "2488:1"]
pub unsafe extern "C" fn xmlCopyNotationTable(
    mut table: xmlNotationTablePtr,
) -> xmlNotationTablePtr {
    return xmlHashCopy(
        table as xmlHashTablePtr,
        Some(
            xmlCopyNotation
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                ) -> *mut std::ffi::c_void,
        ),
    ) as xmlNotationTablePtr;
}
#[no_mangle]
#[c2rust::src_loc = "2502:1"]
pub unsafe extern "C" fn xmlDumpNotationDecl(mut buf: xmlBufferPtr, mut nota: xmlNotationPtr) {
    if buf.is_null() || nota.is_null() {
        return;
    }
    xmlBufferWriteChar(
        buf,
        b"<!NOTATION \0" as *const u8 as *const std::ffi::c_char,
    );
    xmlBufferWriteCHAR(buf, (*nota).name);
    if !((*nota).PublicID).is_null() {
        xmlBufferWriteChar(buf, b" PUBLIC \0" as *const u8 as *const std::ffi::c_char);
        xmlBufferWriteQuotedString(buf, (*nota).PublicID);
        if !((*nota).SystemID).is_null() {
            xmlBufferWriteChar(buf, b" \0" as *const u8 as *const std::ffi::c_char);
            xmlBufferWriteQuotedString(buf, (*nota).SystemID);
        }
    } else {
        xmlBufferWriteChar(buf, b" SYSTEM \0" as *const u8 as *const std::ffi::c_char);
        xmlBufferWriteQuotedString(buf, (*nota).SystemID);
    }
    xmlBufferWriteChar(buf, b" >\n\0" as *const u8 as *const std::ffi::c_char);
}
#[c2rust::src_loc = "2529:1"]
unsafe extern "C" fn xmlDumpNotationDeclScan(
    mut nota: *mut std::ffi::c_void,
    mut buf: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    xmlDumpNotationDecl(buf as xmlBufferPtr, nota as xmlNotationPtr);
}
#[no_mangle]
#[c2rust::src_loc = "2542:1"]
pub unsafe extern "C" fn xmlDumpNotationTable(
    mut buf: xmlBufferPtr,
    mut table: xmlNotationTablePtr,
) {
    if buf.is_null() || table.is_null() {
        return;
    }
    xmlHashScan(
        table as xmlHashTablePtr,
        Some(
            xmlDumpNotationDeclScan
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                ) -> (),
        ),
        buf as *mut std::ffi::c_void,
    );
}
#[c2rust::src_loc = "2573:1"]
unsafe extern "C" fn xmlFreeID(mut id: xmlIDPtr) {
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if id.is_null() {
        return;
    }
    if !((*id).doc).is_null() {
        dict = (*(*id).doc).dict as xmlDictPtr;
    }
    if !((*id).value).is_null() {
        if !((*id).value).is_null()
            && (dict.is_null() || xmlDictOwns(dict, (*id).value) == 0 as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(
                (*id).value as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
    }
    if !((*id).name).is_null() {
        if !((*id).name).is_null()
            && (dict.is_null() || xmlDictOwns(dict, (*id).name) == 0 as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(
                (*id).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
    }
    xmlFree.expect("non-null function pointer")(id as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "2601:1"]
pub unsafe extern "C" fn xmlAddID(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut value: *const xmlChar,
    mut attr: xmlAttrPtr,
) -> xmlIDPtr {
    let mut ret: xmlIDPtr = 0 as *mut xmlID;
    let mut table: xmlIDTablePtr = 0 as *mut xmlIDTable;
    if doc.is_null() {
        return 0 as xmlIDPtr;
    }
    if value.is_null() {
        return 0 as xmlIDPtr;
    }
    if attr.is_null() {
        return 0 as xmlIDPtr;
    }
    table = (*doc).ids as xmlIDTablePtr;
    if table.is_null() {
        table = xmlHashCreateDict(0 as std::ffi::c_int, (*doc).dict as xmlDictPtr) as xmlIDTablePtr;
        (*doc).ids = table as *mut std::ffi::c_void;
    }
    if table.is_null() {
        xmlVErrMemory(
            ctxt,
            b"xmlAddID: Table creation failed!\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlIDPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlID>() as size_t)
        as xmlIDPtr;
    if ret.is_null() {
        xmlVErrMemory(
            ctxt,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlIDPtr;
    }
    (*ret).value = xmlStrdup(value);
    (*ret).doc = doc as *mut _xmlDoc;
    if !ctxt.is_null() && (*ctxt).vstateNr != 0 as std::ffi::c_int {
        if !((*doc).dict).is_null() {
            (*ret).name = xmlDictLookup(
                (*doc).dict as xmlDictPtr,
                (*attr).name,
                -(1 as std::ffi::c_int),
            );
        } else {
            (*ret).name = xmlStrdup((*attr).name);
        }
        (*ret).attr = NULL as xmlAttrPtr;
    } else {
        (*ret).attr = attr;
        (*ret).name = NULL as *const xmlChar;
    }
    (*ret).lineno = xmlGetLineNo((*attr).parent) as std::ffi::c_int;
    if xmlHashAddEntry(
        table as xmlHashTablePtr,
        value,
        ret as *mut std::ffi::c_void,
    ) < 0 as std::ffi::c_int
    {
        if !ctxt.is_null() {
            xmlErrValidNode(
                ctxt,
                (*attr).parent as xmlNodePtr,
                XML_DTD_ID_REDEFINED,
                b"ID %s already defined\n\0" as *const u8 as *const std::ffi::c_char,
                value,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
        xmlFreeID(ret);
        return 0 as xmlIDPtr;
    }
    if !attr.is_null() {
        (*attr).atype = XML_ATTRIBUTE_ID;
    }
    return ret;
}
#[c2rust::src_loc = "2674:1"]
unsafe extern "C" fn xmlFreeIDTableEntry(mut id: *mut std::ffi::c_void, mut name: *const xmlChar) {
    xmlFreeID(id as xmlIDPtr);
}
#[no_mangle]
#[c2rust::src_loc = "2685:1"]
pub unsafe extern "C" fn xmlFreeIDTable(mut table: xmlIDTablePtr) {
    xmlHashFree(
        table as xmlHashTablePtr,
        Some(
            xmlFreeIDTableEntry
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
}
#[no_mangle]
#[c2rust::src_loc = "2703:1"]
pub unsafe extern "C" fn xmlIsID(
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut attr: xmlAttrPtr,
) -> std::ffi::c_int {
    if attr.is_null() || ((*attr).name).is_null() {
        return 0 as std::ffi::c_int;
    }
    if !((*attr).ns).is_null()
        && !((*(*attr).ns).prefix).is_null()
        && strcmp(
            (*attr).name as *mut std::ffi::c_char,
            b"id\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        && strcmp(
            (*(*attr).ns).prefix as *mut std::ffi::c_char,
            b"xml\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
    {
        return 1 as std::ffi::c_int;
    }
    if doc.is_null() {
        return 0 as std::ffi::c_int;
    }
    if ((*doc).intSubset).is_null()
        && ((*doc).extSubset).is_null()
        && (*doc).type_0 as std::ffi::c_uint
            != XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    } else if (*doc).type_0 as std::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if xmlStrEqual(
            b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            (*attr).name,
        ) != 0
            || xmlStrEqual(
                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                (*attr).name,
            ) != 0
                && (elem.is_null()
                    || xmlStrEqual(
                        (*elem).name,
                        b"a\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0)
        {
            return 1 as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int;
    } else if elem.is_null() {
        return 0 as std::ffi::c_int;
    } else {
        let mut attrDecl: xmlAttributePtr = NULL as xmlAttributePtr;
        let mut felem: [xmlChar; 50] = [0; 50];
        let mut fattr: [xmlChar; 50] = [0; 50];
        let mut fullelemname: *mut xmlChar = 0 as *mut xmlChar;
        let mut fullattrname: *mut xmlChar = 0 as *mut xmlChar;
        fullelemname = if !((*elem).ns).is_null() && !((*(*elem).ns).prefix).is_null() {
            xmlBuildQName(
                (*elem).name,
                (*(*elem).ns).prefix,
                felem.as_mut_ptr(),
                50 as std::ffi::c_int,
            )
        } else {
            (*elem).name as *mut xmlChar
        };
        fullattrname = if !((*attr).ns).is_null() && !((*(*attr).ns).prefix).is_null() {
            xmlBuildQName(
                (*attr).name,
                (*(*attr).ns).prefix,
                fattr.as_mut_ptr(),
                50 as std::ffi::c_int,
            )
        } else {
            (*attr).name as *mut xmlChar
        };
        if !fullelemname.is_null() && !fullattrname.is_null() {
            attrDecl = xmlGetDtdAttrDesc((*doc).intSubset as xmlDtdPtr, fullelemname, fullattrname);
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl =
                    xmlGetDtdAttrDesc((*doc).extSubset as xmlDtdPtr, fullelemname, fullattrname);
            }
        }
        if fullattrname != fattr.as_mut_ptr() && fullattrname != (*attr).name as *mut xmlChar {
            xmlFree.expect("non-null function pointer")(fullattrname as *mut std::ffi::c_void);
        }
        if fullelemname != felem.as_mut_ptr() && fullelemname != (*elem).name as *mut xmlChar {
            xmlFree.expect("non-null function pointer")(fullelemname as *mut std::ffi::c_void);
        }
        if !attrDecl.is_null()
            && (*attrDecl).atype as std::ffi::c_uint
                == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
        {
            return 1 as std::ffi::c_int;
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2764:1"]
pub unsafe extern "C" fn xmlRemoveID(mut doc: xmlDocPtr, mut attr: xmlAttrPtr) -> std::ffi::c_int {
    let mut table: xmlIDTablePtr = 0 as *mut xmlIDTable;
    let mut id: xmlIDPtr = 0 as *mut xmlID;
    let mut ID: *mut xmlChar = 0 as *mut xmlChar;
    if doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if attr.is_null() {
        return -(1 as std::ffi::c_int);
    }
    table = (*doc).ids as xmlIDTablePtr;
    if table.is_null() {
        return -(1 as std::ffi::c_int);
    }
    ID = xmlNodeListGetString(doc, (*attr).children, 1 as std::ffi::c_int);
    if ID.is_null() {
        return -(1 as std::ffi::c_int);
    }
    id = xmlHashLookup(table as xmlHashTablePtr, ID) as xmlIDPtr;
    if id.is_null() || (*id).attr != attr {
        xmlFree.expect("non-null function pointer")(ID as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    xmlHashRemoveEntry(
        table as xmlHashTablePtr,
        ID,
        Some(
            xmlFreeIDTableEntry
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
    xmlFree.expect("non-null function pointer")(ID as *mut std::ffi::c_void);
    (*attr).atype = 0 as xmlAttributeType;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2802:1"]
pub unsafe extern "C" fn xmlGetID(mut doc: xmlDocPtr, mut ID: *const xmlChar) -> xmlAttrPtr {
    let mut table: xmlIDTablePtr = 0 as *mut xmlIDTable;
    let mut id: xmlIDPtr = 0 as *mut xmlID;
    if doc.is_null() {
        return 0 as xmlAttrPtr;
    }
    if ID.is_null() {
        return 0 as xmlAttrPtr;
    }
    table = (*doc).ids as xmlIDTablePtr;
    if table.is_null() {
        return 0 as xmlAttrPtr;
    }
    id = xmlHashLookup(table as xmlHashTablePtr, ID) as xmlIDPtr;
    if id.is_null() {
        return 0 as xmlAttrPtr;
    }
    if ((*id).attr).is_null() {
        return doc as xmlAttrPtr;
    }
    return (*id).attr;
}
#[c2rust::src_loc = "2859:1"]
unsafe extern "C" fn xmlFreeRef(mut lk: xmlLinkPtr) {
    let mut ref_0: xmlRefPtr = xmlLinkGetData(lk) as xmlRefPtr;
    if ref_0.is_null() {
        return;
    }
    if !((*ref_0).value).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*ref_0).value as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
    if !((*ref_0).name).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*ref_0).name as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
    xmlFree.expect("non-null function pointer")(ref_0 as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "2876:1"]
unsafe extern "C" fn xmlFreeRefTableEntry(
    mut payload: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut list_ref: xmlListPtr = payload as xmlListPtr;
    if list_ref.is_null() {
        return;
    }
    xmlListDelete(list_ref);
}
#[c2rust::src_loc = "2890:1"]
unsafe extern "C" fn xmlWalkRemoveRef(
    mut data: *const std::ffi::c_void,
    mut user: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut attr0: xmlAttrPtr = (*(data as xmlRefPtr)).attr;
    let mut attr1: xmlAttrPtr = (*(user as xmlRemoveMemoPtr)).ap;
    let mut ref_list: xmlListPtr = (*(user as xmlRemoveMemoPtr)).l;
    if attr0 == attr1 {
        xmlListRemoveFirst(ref_list, data as *mut std::ffi::c_void);
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "2911:1"]
unsafe extern "C" fn xmlDummyCompare(
    mut data0: *const std::ffi::c_void,
    mut data1: *const std::ffi::c_void,
) -> std::ffi::c_int {
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2929:1"]
pub unsafe extern "C" fn xmlAddRef(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut value: *const xmlChar,
    mut attr: xmlAttrPtr,
) -> xmlRefPtr {
    let mut current_block: u64;
    let mut ret: xmlRefPtr = 0 as *mut xmlRef;
    let mut table: xmlRefTablePtr = 0 as *mut xmlRefTable;
    let mut ref_list: xmlListPtr = 0 as *mut xmlList;
    if doc.is_null() {
        return 0 as xmlRefPtr;
    }
    if value.is_null() {
        return 0 as xmlRefPtr;
    }
    if attr.is_null() {
        return 0 as xmlRefPtr;
    }
    table = (*doc).refs as xmlRefTablePtr;
    if table.is_null() {
        table =
            xmlHashCreateDict(0 as std::ffi::c_int, (*doc).dict as xmlDictPtr) as xmlRefTablePtr;
        (*doc).refs = table as *mut std::ffi::c_void;
    }
    if table.is_null() {
        xmlVErrMemory(
            ctxt,
            b"xmlAddRef: Table creation failed!\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlRefPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlRef>() as size_t)
        as xmlRefPtr;
    if ret.is_null() {
        xmlVErrMemory(
            ctxt,
            b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlRefPtr;
    }
    (*ret).value = xmlStrdup(value);
    if !ctxt.is_null() && (*ctxt).vstateNr != 0 as std::ffi::c_int {
        (*ret).name = xmlStrdup((*attr).name);
        (*ret).attr = NULL as xmlAttrPtr;
    } else {
        (*ret).name = NULL as *const xmlChar;
        (*ret).attr = attr;
    }
    (*ret).lineno = xmlGetLineNo((*attr).parent) as std::ffi::c_int;
    ref_list = xmlHashLookup(table as xmlHashTablePtr, value) as xmlListPtr;
    if ref_list.is_null() {
        ref_list = xmlListCreate(
            Some(xmlFreeRef as unsafe extern "C" fn(xmlLinkPtr) -> ()),
            Some(
                xmlDummyCompare
                    as unsafe extern "C" fn(
                        *const std::ffi::c_void,
                        *const std::ffi::c_void,
                    ) -> std::ffi::c_int,
            ),
        );
        if ref_list.is_null() {
            xmlErrValid(
                NULL as xmlValidCtxtPtr,
                XML_ERR_INTERNAL_ERROR,
                b"xmlAddRef: Reference list creation failed!\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const std::ffi::c_char,
            );
            current_block = 6998401748443514076;
        } else if xmlHashAddEntry(
            table as xmlHashTablePtr,
            value,
            ref_list as *mut std::ffi::c_void,
        ) < 0 as std::ffi::c_int
        {
            xmlListDelete(ref_list);
            xmlErrValid(
                NULL as xmlValidCtxtPtr,
                XML_ERR_INTERNAL_ERROR,
                b"xmlAddRef: Reference list insertion failed!\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const std::ffi::c_char,
            );
            current_block = 6998401748443514076;
        } else {
            current_block = 14648156034262866959;
        }
    } else {
        current_block = 14648156034262866959;
    }
    match current_block {
        14648156034262866959 => {
            if xmlListAppend(ref_list, ret as *mut std::ffi::c_void) != 0 as std::ffi::c_int {
                xmlErrValid(
                    NULL as xmlValidCtxtPtr,
                    XML_ERR_INTERNAL_ERROR,
                    b"xmlAddRef: Reference list insertion failed!\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
            } else {
                return ret;
            }
        }
        _ => {}
    }
    if !ret.is_null() {
        if !((*ret).value).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*ret).value as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
        if !((*ret).name).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*ret).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
    }
    return 0 as xmlRefPtr;
}
#[no_mangle]
#[c2rust::src_loc = "3027:1"]
pub unsafe extern "C" fn xmlFreeRefTable(mut table: xmlRefTablePtr) {
    xmlHashFree(
        table as xmlHashTablePtr,
        Some(
            xmlFreeRefTableEntry
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
}
#[no_mangle]
#[c2rust::src_loc = "3044:1"]
pub unsafe extern "C" fn xmlIsRef(
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut attr: xmlAttrPtr,
) -> std::ffi::c_int {
    if attr.is_null() {
        return 0 as std::ffi::c_int;
    }
    if doc.is_null() {
        doc = (*attr).doc as xmlDocPtr;
        if doc.is_null() {
            return 0 as std::ffi::c_int;
        }
    }
    if ((*doc).intSubset).is_null() && ((*doc).extSubset).is_null() {
        return 0 as std::ffi::c_int;
    } else if (*doc).type_0 as std::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    } else {
        let mut attrDecl: xmlAttributePtr = 0 as *mut xmlAttribute;
        if elem.is_null() {
            return 0 as std::ffi::c_int;
        }
        attrDecl = xmlGetDtdAttrDesc((*doc).intSubset as xmlDtdPtr, (*elem).name, (*attr).name);
        if attrDecl.is_null() && !((*doc).extSubset).is_null() {
            attrDecl = xmlGetDtdAttrDesc((*doc).extSubset as xmlDtdPtr, (*elem).name, (*attr).name);
        }
        if !attrDecl.is_null()
            && ((*attrDecl).atype as std::ffi::c_uint
                == XML_ATTRIBUTE_IDREF as std::ffi::c_int as std::ffi::c_uint
                || (*attrDecl).atype as std::ffi::c_uint
                    == XML_ATTRIBUTE_IDREFS as std::ffi::c_int as std::ffi::c_uint)
        {
            return 1 as std::ffi::c_int;
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3084:1"]
pub unsafe extern "C" fn xmlRemoveRef(mut doc: xmlDocPtr, mut attr: xmlAttrPtr) -> std::ffi::c_int {
    let mut ref_list: xmlListPtr = 0 as *mut xmlList;
    let mut table: xmlRefTablePtr = 0 as *mut xmlRefTable;
    let mut ID: *mut xmlChar = 0 as *mut xmlChar;
    let mut target: xmlRemoveMemo = xmlRemoveMemo_t {
        l: 0 as *mut xmlList,
        ap: 0 as *mut xmlAttr,
    };
    if doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if attr.is_null() {
        return -(1 as std::ffi::c_int);
    }
    table = (*doc).refs as xmlRefTablePtr;
    if table.is_null() {
        return -(1 as std::ffi::c_int);
    }
    ID = xmlNodeListGetString(doc, (*attr).children, 1 as std::ffi::c_int);
    if ID.is_null() {
        return -(1 as std::ffi::c_int);
    }
    ref_list = xmlHashLookup(table as xmlHashTablePtr, ID) as xmlListPtr;
    if ref_list.is_null() {
        xmlFree.expect("non-null function pointer")(ID as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    target.l = ref_list;
    target.ap = attr;
    xmlListWalk(
        ref_list,
        Some(
            xmlWalkRemoveRef
                as unsafe extern "C" fn(
                    *const std::ffi::c_void,
                    *mut std::ffi::c_void,
                ) -> std::ffi::c_int,
        ),
        &mut target as *mut xmlRemoveMemo as *mut std::ffi::c_void,
    );
    if xmlListEmpty(ref_list) != 0 {
        xmlHashUpdateEntry(
            table as xmlHashTablePtr,
            ID,
            NULL as *mut std::ffi::c_void,
            Some(
                xmlFreeRefTableEntry
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
        );
    }
    xmlFree.expect("non-null function pointer")(ID as *mut std::ffi::c_void);
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3140:1"]
pub unsafe extern "C" fn xmlGetRefs(mut doc: xmlDocPtr, mut ID: *const xmlChar) -> xmlListPtr {
    let mut table: xmlRefTablePtr = 0 as *mut xmlRefTable;
    if doc.is_null() {
        return 0 as xmlListPtr;
    }
    if ID.is_null() {
        return 0 as xmlListPtr;
    }
    table = (*doc).refs as xmlRefTablePtr;
    if table.is_null() {
        return 0 as xmlListPtr;
    }
    return xmlHashLookup(table as xmlHashTablePtr, ID) as xmlListPtr;
}
#[no_mangle]
#[c2rust::src_loc = "3175:1"]
pub unsafe extern "C" fn xmlGetDtdElementDesc(
    mut dtd: xmlDtdPtr,
    mut name: *const xmlChar,
) -> xmlElementPtr {
    let mut table: xmlElementTablePtr = 0 as *mut xmlElementTable;
    let mut cur: xmlElementPtr = 0 as *mut xmlElement;
    let mut uqname: *mut xmlChar = NULL as *mut xmlChar;
    let mut prefix: *mut xmlChar = NULL as *mut xmlChar;
    if dtd.is_null() || name.is_null() {
        return 0 as xmlElementPtr;
    }
    if ((*dtd).elements).is_null() {
        return 0 as xmlElementPtr;
    }
    table = (*dtd).elements as xmlElementTablePtr;
    uqname = xmlSplitQName2(name, &mut prefix);
    if !uqname.is_null() {
        name = uqname;
    }
    cur = xmlHashLookup2(table as xmlHashTablePtr, name, prefix) as xmlElementPtr;
    if !prefix.is_null() {
        xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
    }
    if !uqname.is_null() {
        xmlFree.expect("non-null function pointer")(uqname as *mut std::ffi::c_void);
    }
    return cur;
}
#[c2rust::src_loc = "3205:1"]
unsafe extern "C" fn xmlGetDtdElementDesc2(
    mut dtd: xmlDtdPtr,
    mut name: *const xmlChar,
    mut create: std::ffi::c_int,
) -> xmlElementPtr {
    let mut table: xmlElementTablePtr = 0 as *mut xmlElementTable;
    let mut cur: xmlElementPtr = 0 as *mut xmlElement;
    let mut uqname: *mut xmlChar = NULL as *mut xmlChar;
    let mut prefix: *mut xmlChar = NULL as *mut xmlChar;
    if dtd.is_null() {
        return 0 as xmlElementPtr;
    }
    if ((*dtd).elements).is_null() {
        let mut dict: xmlDictPtr = NULL as xmlDictPtr;
        if !((*dtd).doc).is_null() {
            dict = (*(*dtd).doc).dict as xmlDictPtr;
        }
        if create == 0 {
            return 0 as xmlElementPtr;
        }
        table = (*dtd).elements as xmlElementTablePtr;
        if table.is_null() {
            table = xmlHashCreateDict(0 as std::ffi::c_int, dict) as xmlElementTablePtr;
            (*dtd).elements = table as *mut std::ffi::c_void;
        }
        if table.is_null() {
            xmlVErrMemory(
                NULL as xmlValidCtxtPtr,
                b"element table allocation failed\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as xmlElementPtr;
        }
    }
    table = (*dtd).elements as xmlElementTablePtr;
    uqname = xmlSplitQName2(name, &mut prefix);
    if !uqname.is_null() {
        name = uqname;
    }
    cur = xmlHashLookup2(table as xmlHashTablePtr, name, prefix) as xmlElementPtr;
    if cur.is_null() && create != 0 {
        cur = xmlMalloc.expect("non-null function pointer")(
            ::core::mem::size_of::<xmlElement>() as size_t
        ) as xmlElementPtr;
        if cur.is_null() {
            xmlVErrMemory(
                NULL as xmlValidCtxtPtr,
                b"malloc failed\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as xmlElementPtr;
        }
        memset(
            cur as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlElement>() as size_t,
        );
        (*cur).type_0 = XML_ELEMENT_DECL;
        (*cur).name = xmlStrdup(name);
        (*cur).prefix = xmlStrdup(prefix);
        (*cur).etype = XML_ELEMENT_TYPE_UNDEFINED;
        xmlHashAddEntry2(
            table as xmlHashTablePtr,
            name,
            prefix,
            cur as *mut std::ffi::c_void,
        );
    }
    if !prefix.is_null() {
        xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
    }
    if !uqname.is_null() {
        xmlFree.expect("non-null function pointer")(uqname as *mut std::ffi::c_void);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "3273:1"]
pub unsafe extern "C" fn xmlGetDtdQElementDesc(
    mut dtd: xmlDtdPtr,
    mut name: *const xmlChar,
    mut prefix: *const xmlChar,
) -> xmlElementPtr {
    let mut table: xmlElementTablePtr = 0 as *mut xmlElementTable;
    if dtd.is_null() {
        return 0 as xmlElementPtr;
    }
    if ((*dtd).elements).is_null() {
        return 0 as xmlElementPtr;
    }
    table = (*dtd).elements as xmlElementTablePtr;
    return xmlHashLookup2(table as xmlHashTablePtr, name, prefix) as xmlElementPtr;
}
#[no_mangle]
#[c2rust::src_loc = "3297:1"]
pub unsafe extern "C" fn xmlGetDtdAttrDesc(
    mut dtd: xmlDtdPtr,
    mut elem: *const xmlChar,
    mut name: *const xmlChar,
) -> xmlAttributePtr {
    let mut table: xmlAttributeTablePtr = 0 as *mut xmlAttributeTable;
    let mut cur: xmlAttributePtr = 0 as *mut xmlAttribute;
    let mut uqname: *mut xmlChar = NULL as *mut xmlChar;
    let mut prefix: *mut xmlChar = NULL as *mut xmlChar;
    if dtd.is_null() {
        return 0 as xmlAttributePtr;
    }
    if ((*dtd).attributes).is_null() {
        return 0 as xmlAttributePtr;
    }
    table = (*dtd).attributes as xmlAttributeTablePtr;
    if table.is_null() {
        return 0 as xmlAttributePtr;
    }
    uqname = xmlSplitQName2(name, &mut prefix);
    if !uqname.is_null() {
        cur = xmlHashLookup3(table as xmlHashTablePtr, uqname, prefix, elem) as xmlAttributePtr;
        if !prefix.is_null() {
            xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
        }
        if !uqname.is_null() {
            xmlFree.expect("non-null function pointer")(uqname as *mut std::ffi::c_void);
        }
    } else {
        cur = xmlHashLookup3(table as xmlHashTablePtr, name, NULL as *const xmlChar, elem)
            as xmlAttributePtr;
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "3334:1"]
pub unsafe extern "C" fn xmlGetDtdQAttrDesc(
    mut dtd: xmlDtdPtr,
    mut elem: *const xmlChar,
    mut name: *const xmlChar,
    mut prefix: *const xmlChar,
) -> xmlAttributePtr {
    let mut table: xmlAttributeTablePtr = 0 as *mut xmlAttributeTable;
    if dtd.is_null() {
        return 0 as xmlAttributePtr;
    }
    if ((*dtd).attributes).is_null() {
        return 0 as xmlAttributePtr;
    }
    table = (*dtd).attributes as xmlAttributeTablePtr;
    return xmlHashLookup3(table as xmlHashTablePtr, name, prefix, elem) as xmlAttributePtr;
}
#[no_mangle]
#[c2rust::src_loc = "3356:1"]
pub unsafe extern "C" fn xmlGetDtdNotationDesc(
    mut dtd: xmlDtdPtr,
    mut name: *const xmlChar,
) -> xmlNotationPtr {
    let mut table: xmlNotationTablePtr = 0 as *mut xmlNotationTable;
    if dtd.is_null() {
        return 0 as xmlNotationPtr;
    }
    if ((*dtd).notations).is_null() {
        return 0 as xmlNotationPtr;
    }
    table = (*dtd).notations as xmlNotationTablePtr;
    return xmlHashLookup(table as xmlHashTablePtr, name) as xmlNotationPtr;
}
#[no_mangle]
#[c2rust::src_loc = "3380:1"]
pub unsafe extern "C" fn xmlValidateNotationUse(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut notationName: *const xmlChar,
) -> std::ffi::c_int {
    let mut notaDecl: xmlNotationPtr = 0 as *mut xmlNotation;
    if doc.is_null() || ((*doc).intSubset).is_null() || notationName.is_null() {
        return -(1 as std::ffi::c_int);
    }
    notaDecl = xmlGetDtdNotationDesc((*doc).intSubset as xmlDtdPtr, notationName);
    if notaDecl.is_null() && !((*doc).extSubset).is_null() {
        notaDecl = xmlGetDtdNotationDesc((*doc).extSubset as xmlDtdPtr, notationName);
    }
    if notaDecl.is_null() && !ctxt.is_null() {
        xmlErrValidNode(
            ctxt,
            doc as xmlNodePtr,
            XML_DTD_UNKNOWN_NOTATION,
            b"NOTATION %s is not declared\n\0" as *const u8 as *const std::ffi::c_char,
            notationName,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3412:1"]
pub unsafe extern "C" fn xmlIsMixedElement(
    mut doc: xmlDocPtr,
    mut name: *const xmlChar,
) -> std::ffi::c_int {
    let mut elemDecl: xmlElementPtr = 0 as *mut xmlElement;
    if doc.is_null() || ((*doc).intSubset).is_null() {
        return -(1 as std::ffi::c_int);
    }
    elemDecl = xmlGetDtdElementDesc((*doc).intSubset as xmlDtdPtr, name);
    if elemDecl.is_null() && !((*doc).extSubset).is_null() {
        elemDecl = xmlGetDtdElementDesc((*doc).extSubset as xmlDtdPtr, name);
    }
    if elemDecl.is_null() {
        return -(1 as std::ffi::c_int);
    }
    match (*elemDecl).etype as std::ffi::c_uint {
        0 => return -(1 as std::ffi::c_int),
        4 => return 0 as std::ffi::c_int,
        1 | 2 | 3 => return 1 as std::ffi::c_int,
        _ => {}
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "3441:1"]
unsafe extern "C" fn xmlIsDocNameStartChar(
    mut doc: xmlDocPtr,
    mut c: std::ffi::c_int,
) -> std::ffi::c_int {
    if doc.is_null() || (*doc).properties & XML_DOC_OLD10 as std::ffi::c_int == 0 as std::ffi::c_int
    {
        if c >= 'a' as i32 && c <= 'z' as i32
            || c >= 'A' as i32 && c <= 'Z' as i32
            || c == '_' as i32
            || c == ':' as i32
            || c >= 0xc0 as std::ffi::c_int && c <= 0xd6 as std::ffi::c_int
            || c >= 0xd8 as std::ffi::c_int && c <= 0xf6 as std::ffi::c_int
            || c >= 0xf8 as std::ffi::c_int && c <= 0x2ff as std::ffi::c_int
            || c >= 0x370 as std::ffi::c_int && c <= 0x37d as std::ffi::c_int
            || c >= 0x37f as std::ffi::c_int && c <= 0x1fff as std::ffi::c_int
            || c >= 0x200c as std::ffi::c_int && c <= 0x200d as std::ffi::c_int
            || c >= 0x2070 as std::ffi::c_int && c <= 0x218f as std::ffi::c_int
            || c >= 0x2c00 as std::ffi::c_int && c <= 0x2fef as std::ffi::c_int
            || c >= 0x3001 as std::ffi::c_int && c <= 0xd7ff as std::ffi::c_int
            || c >= 0xf900 as std::ffi::c_int && c <= 0xfdcf as std::ffi::c_int
            || c >= 0xfdf0 as std::ffi::c_int && c <= 0xfffd as std::ffi::c_int
            || c >= 0x10000 as std::ffi::c_int && c <= 0xeffff as std::ffi::c_int
        {
            return 1 as std::ffi::c_int;
        }
    } else if (if c < 0x100 as std::ffi::c_int {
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
        || c == '_' as i32
        || c == ':' as i32
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "3471:1"]
unsafe extern "C" fn xmlIsDocNameChar(
    mut doc: xmlDocPtr,
    mut c: std::ffi::c_int,
) -> std::ffi::c_int {
    if doc.is_null() || (*doc).properties & XML_DOC_OLD10 as std::ffi::c_int == 0 as std::ffi::c_int
    {
        if c >= 'a' as i32 && c <= 'z' as i32
            || c >= 'A' as i32 && c <= 'Z' as i32
            || c >= '0' as i32 && c <= '9' as i32
            || c == '_' as i32
            || c == ':' as i32
            || c == '-' as i32
            || c == '.' as i32
            || c == 0xb7 as std::ffi::c_int
            || c >= 0xc0 as std::ffi::c_int && c <= 0xd6 as std::ffi::c_int
            || c >= 0xd8 as std::ffi::c_int && c <= 0xf6 as std::ffi::c_int
            || c >= 0xf8 as std::ffi::c_int && c <= 0x2ff as std::ffi::c_int
            || c >= 0x300 as std::ffi::c_int && c <= 0x36f as std::ffi::c_int
            || c >= 0x370 as std::ffi::c_int && c <= 0x37d as std::ffi::c_int
            || c >= 0x37f as std::ffi::c_int && c <= 0x1fff as std::ffi::c_int
            || c >= 0x200c as std::ffi::c_int && c <= 0x200d as std::ffi::c_int
            || c >= 0x203f as std::ffi::c_int && c <= 0x2040 as std::ffi::c_int
            || c >= 0x2070 as std::ffi::c_int && c <= 0x218f as std::ffi::c_int
            || c >= 0x2c00 as std::ffi::c_int && c <= 0x2fef as std::ffi::c_int
            || c >= 0x3001 as std::ffi::c_int && c <= 0xd7ff as std::ffi::c_int
            || c >= 0xf900 as std::ffi::c_int && c <= 0xfdcf as std::ffi::c_int
            || c >= 0xfdf0 as std::ffi::c_int && c <= 0xfffd as std::ffi::c_int
            || c >= 0x10000 as std::ffi::c_int && c <= 0xeffff as std::ffi::c_int
        {
            return 1 as std::ffi::c_int;
        }
    } else if (if c < 0x100 as std::ffi::c_int {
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
        }) != 0
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "3519:1"]
unsafe extern "C" fn xmlValidateNameValueInternal(
    mut doc: xmlDocPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut val: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    if value.is_null() {
        return 0 as std::ffi::c_int;
    }
    cur = value;
    val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
    cur = cur.offset(len as isize);
    if xmlIsDocNameStartChar(doc, val) == 0 {
        return 0 as std::ffi::c_int;
    }
    val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
    cur = cur.offset(len as isize);
    while xmlIsDocNameChar(doc, val) != 0 {
        val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
        cur = cur.offset(len as isize);
    }
    if val != 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3552:1"]
pub unsafe extern "C" fn xmlValidateNameValue(mut value: *const xmlChar) -> std::ffi::c_int {
    return xmlValidateNameValueInternal(NULL as xmlDocPtr, value);
}
#[c2rust::src_loc = "3567:1"]
unsafe extern "C" fn xmlValidateNamesValueInternal(
    mut doc: xmlDocPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut val: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    if value.is_null() {
        return 0 as std::ffi::c_int;
    }
    cur = value;
    val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
    cur = cur.offset(len as isize);
    if xmlIsDocNameStartChar(doc, val) == 0 {
        return 0 as std::ffi::c_int;
    }
    val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
    cur = cur.offset(len as isize);
    while xmlIsDocNameChar(doc, val) != 0 {
        val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
        cur = cur.offset(len as isize);
    }
    while val == 0x20 as std::ffi::c_int {
        while val == 0x20 as std::ffi::c_int {
            val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
            cur = cur.offset(len as isize);
        }
        if xmlIsDocNameStartChar(doc, val) == 0 {
            return 0 as std::ffi::c_int;
        }
        val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
        cur = cur.offset(len as isize);
        while xmlIsDocNameChar(doc, val) != 0 {
            val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
            cur = cur.offset(len as isize);
        }
    }
    if val != 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3620:1"]
pub unsafe extern "C" fn xmlValidateNamesValue(mut value: *const xmlChar) -> std::ffi::c_int {
    return xmlValidateNamesValueInternal(NULL as xmlDocPtr, value);
}
#[c2rust::src_loc = "3637:1"]
unsafe extern "C" fn xmlValidateNmtokenValueInternal(
    mut doc: xmlDocPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut val: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    if value.is_null() {
        return 0 as std::ffi::c_int;
    }
    cur = value;
    val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
    cur = cur.offset(len as isize);
    if xmlIsDocNameChar(doc, val) == 0 {
        return 0 as std::ffi::c_int;
    }
    val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
    cur = cur.offset(len as isize);
    while xmlIsDocNameChar(doc, val) != 0 {
        val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
        cur = cur.offset(len as isize);
    }
    if val != 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3673:1"]
pub unsafe extern "C" fn xmlValidateNmtokenValue(mut value: *const xmlChar) -> std::ffi::c_int {
    return xmlValidateNmtokenValueInternal(NULL as xmlDocPtr, value);
}
#[c2rust::src_loc = "3690:1"]
unsafe extern "C" fn xmlValidateNmtokensValueInternal(
    mut doc: xmlDocPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut val: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    if value.is_null() {
        return 0 as std::ffi::c_int;
    }
    cur = value;
    val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
    cur = cur.offset(len as isize);
    while if val < 0x100 as std::ffi::c_int {
        (val == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= val && val <= 0xa as std::ffi::c_int
            || val == 0xd as std::ffi::c_int) as std::ffi::c_int
    } else {
        0 as std::ffi::c_int
    } != 0
    {
        val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
        cur = cur.offset(len as isize);
    }
    if xmlIsDocNameChar(doc, val) == 0 {
        return 0 as std::ffi::c_int;
    }
    while xmlIsDocNameChar(doc, val) != 0 {
        val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
        cur = cur.offset(len as isize);
    }
    while val == 0x20 as std::ffi::c_int {
        while val == 0x20 as std::ffi::c_int {
            val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
            cur = cur.offset(len as isize);
        }
        if val == 0 as std::ffi::c_int {
            return 1 as std::ffi::c_int;
        }
        if xmlIsDocNameChar(doc, val) == 0 {
            return 0 as std::ffi::c_int;
        }
        val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
        cur = cur.offset(len as isize);
        while xmlIsDocNameChar(doc, val) != 0 {
            val = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut len);
            cur = cur.offset(len as isize);
        }
    }
    if val != 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3749:1"]
pub unsafe extern "C" fn xmlValidateNmtokensValue(mut value: *const xmlChar) -> std::ffi::c_int {
    return xmlValidateNmtokensValueInternal(NULL as xmlDocPtr, value);
}
#[no_mangle]
#[c2rust::src_loc = "3769:1"]
pub unsafe extern "C" fn xmlValidateNotationDecl(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut nota: xmlNotationPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    return ret;
}
#[c2rust::src_loc = "3788:1"]
unsafe extern "C" fn xmlValidateAttributeValueInternal(
    mut doc: xmlDocPtr,
    mut type_0: xmlAttributeType,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    match type_0 as std::ffi::c_uint {
        6 | 4 => return xmlValidateNamesValueInternal(doc, value),
        5 | 3 | 2 | 10 => return xmlValidateNameValueInternal(doc, value),
        8 | 9 => return xmlValidateNmtokensValueInternal(doc, value),
        7 => return xmlValidateNmtokenValueInternal(doc, value),
        1 | _ => {}
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3835:1"]
pub unsafe extern "C" fn xmlValidateAttributeValue(
    mut type_0: xmlAttributeType,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    return xmlValidateAttributeValueInternal(NULL as xmlDocPtr, type_0, value);
}
#[c2rust::src_loc = "3869:1"]
unsafe extern "C" fn xmlValidateAttributeValue2(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut name: *const xmlChar,
    mut type_0: xmlAttributeType,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    match type_0 as std::ffi::c_uint {
        5 => {
            let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
            ent = xmlGetDocEntity(doc as *const xmlDoc, value);
            if ent.is_null() && (*doc).standalone == 1 as std::ffi::c_int {
                (*doc).standalone = 0 as std::ffi::c_int;
                ent = xmlGetDocEntity(doc as *const xmlDoc, value);
            }
            if ent.is_null() {
                xmlErrValidNode(
                    ctxt,
                    doc as xmlNodePtr,
                    XML_DTD_UNKNOWN_ENTITY,
                    b"ENTITY attribute %s reference an unknown entity \"%s\"\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                    value,
                    NULL as *const xmlChar,
                );
                ret = 0 as std::ffi::c_int;
            } else if (*ent).etype as std::ffi::c_uint
                != XML_EXTERNAL_GENERAL_UNPARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
            {
                xmlErrValidNode(
                    ctxt,
                    doc as xmlNodePtr,
                    XML_DTD_ENTITY_TYPE,
                    b"ENTITY attribute %s reference an entity \"%s\" of wrong type\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                    value,
                    NULL as *const xmlChar,
                );
                ret = 0 as std::ffi::c_int;
            }
        }
        6 => {
            let mut dup: *mut xmlChar = 0 as *mut xmlChar;
            let mut nam: *mut xmlChar = NULL as *mut xmlChar;
            let mut cur: *mut xmlChar = 0 as *mut xmlChar;
            let mut save: xmlChar = 0;
            let mut ent_0: xmlEntityPtr = 0 as *mut xmlEntity;
            dup = xmlStrdup(value);
            if dup.is_null() {
                return 0 as std::ffi::c_int;
            }
            cur = dup;
            while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                nam = cur;
                while *cur as std::ffi::c_int != 0 as std::ffi::c_int
                    && !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                            && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
                {
                    cur = cur.offset(1);
                }
                save = *cur;
                *cur = 0 as xmlChar;
                ent_0 = xmlGetDocEntity(doc as *const xmlDoc, nam);
                if ent_0.is_null() {
                    xmlErrValidNode(
                        ctxt,
                        doc as xmlNodePtr,
                        XML_DTD_UNKNOWN_ENTITY,
                        b"ENTITIES attribute %s reference an unknown entity \"%s\"\n\0" as *const u8
                            as *const std::ffi::c_char,
                        name,
                        nam,
                        NULL as *const xmlChar,
                    );
                    ret = 0 as std::ffi::c_int;
                } else if (*ent_0).etype as std::ffi::c_uint
                    != XML_EXTERNAL_GENERAL_UNPARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlErrValidNode(
                        ctxt,
                        doc as xmlNodePtr,
                        XML_DTD_ENTITY_TYPE,
                        b"ENTITIES attribute %s reference an entity \"%s\" of wrong type\n\0"
                            as *const u8 as *const std::ffi::c_char,
                        name,
                        nam,
                        NULL as *const xmlChar,
                    );
                    ret = 0 as std::ffi::c_int;
                }
                if save as std::ffi::c_int == 0 as std::ffi::c_int {
                    break;
                }
                *cur = save;
                while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    cur = cur.offset(1);
                }
            }
            xmlFree.expect("non-null function pointer")(dup as *mut std::ffi::c_void);
        }
        10 => {
            let mut nota: xmlNotationPtr = 0 as *mut xmlNotation;
            nota = xmlGetDtdNotationDesc((*doc).intSubset as xmlDtdPtr, value);
            if nota.is_null() && !((*doc).extSubset).is_null() {
                nota = xmlGetDtdNotationDesc((*doc).extSubset as xmlDtdPtr, value);
            }
            if nota.is_null() {
                xmlErrValidNode(
                    ctxt,
                    doc as xmlNodePtr,
                    XML_DTD_UNKNOWN_NOTATION,
                    b"NOTATION attribute %s reference an unknown notation \"%s\"\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                    value,
                    NULL as *const xmlChar,
                );
                ret = 0 as std::ffi::c_int;
            }
        }
        4 | 3 | 2 | 8 | 9 | 7 | 1 | _ => {}
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3985:1"]
pub unsafe extern "C" fn xmlValidCtxtNormalizeAttributeValue(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut name: *const xmlChar,
    mut value: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut dst: *mut xmlChar = 0 as *mut xmlChar;
    let mut src: *const xmlChar = 0 as *const xmlChar;
    let mut attrDecl: xmlAttributePtr = NULL as xmlAttributePtr;
    let mut extsubset: std::ffi::c_int = 0 as std::ffi::c_int;
    if doc.is_null() {
        return 0 as *mut xmlChar;
    }
    if elem.is_null() {
        return 0 as *mut xmlChar;
    }
    if name.is_null() {
        return 0 as *mut xmlChar;
    }
    if value.is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*elem).ns).is_null() && !((*(*elem).ns).prefix).is_null() {
        let mut fn_0: [xmlChar; 50] = [0; 50];
        let mut fullname: *mut xmlChar = 0 as *mut xmlChar;
        fullname = xmlBuildQName(
            (*elem).name,
            (*(*elem).ns).prefix,
            fn_0.as_mut_ptr(),
            50 as std::ffi::c_int,
        );
        if fullname.is_null() {
            return 0 as *mut xmlChar;
        }
        attrDecl = xmlGetDtdAttrDesc((*doc).intSubset as xmlDtdPtr, fullname, name);
        if attrDecl.is_null() && !((*doc).extSubset).is_null() {
            attrDecl = xmlGetDtdAttrDesc((*doc).extSubset as xmlDtdPtr, fullname, name);
            if !attrDecl.is_null() {
                extsubset = 1 as std::ffi::c_int;
            }
        }
        if fullname != fn_0.as_mut_ptr() && fullname != (*elem).name as *mut xmlChar {
            xmlFree.expect("non-null function pointer")(fullname as *mut std::ffi::c_void);
        }
    }
    if attrDecl.is_null() && !((*doc).intSubset).is_null() {
        attrDecl = xmlGetDtdAttrDesc((*doc).intSubset as xmlDtdPtr, (*elem).name, name);
    }
    if attrDecl.is_null() && !((*doc).extSubset).is_null() {
        attrDecl = xmlGetDtdAttrDesc((*doc).extSubset as xmlDtdPtr, (*elem).name, name);
        if !attrDecl.is_null() {
            extsubset = 1 as std::ffi::c_int;
        }
    }
    if attrDecl.is_null() {
        return 0 as *mut xmlChar;
    }
    if (*attrDecl).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_CDATA as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    ret = xmlStrdup(value);
    if ret.is_null() {
        return 0 as *mut xmlChar;
    }
    src = value;
    dst = ret;
    while *src as std::ffi::c_int == 0x20 as std::ffi::c_int {
        src = src.offset(1);
    }
    while *src as std::ffi::c_int != 0 as std::ffi::c_int {
        if *src as std::ffi::c_int == 0x20 as std::ffi::c_int {
            while *src as std::ffi::c_int == 0x20 as std::ffi::c_int {
                src = src.offset(1);
            }
            if *src as std::ffi::c_int != 0 as std::ffi::c_int {
                let fresh11 = dst;
                dst = dst.offset(1);
                *fresh11 = 0x20 as xmlChar;
            }
        } else {
            let fresh12 = src;
            src = src.offset(1);
            let fresh13 = dst;
            dst = dst.offset(1);
            *fresh13 = *fresh12;
        }
    }
    *dst = 0 as xmlChar;
    if (*doc).standalone != 0 && extsubset == 1 as std::ffi::c_int && xmlStrEqual(value, ret) == 0 {
        xmlErrValidNode(
            ctxt,
            elem,
            XML_DTD_NOT_STANDALONE,
            b"standalone: %s on %s value had to be normalized based on external subset declaration\n\0"
                as *const u8 as *const std::ffi::c_char,
            name,
            (*elem).name,
            NULL as *const xmlChar,
        );
        (*ctxt).valid = 0 as std::ffi::c_int;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4071:1"]
pub unsafe extern "C" fn xmlValidNormalizeAttributeValue(
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut name: *const xmlChar,
    mut value: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut dst: *mut xmlChar = 0 as *mut xmlChar;
    let mut src: *const xmlChar = 0 as *const xmlChar;
    let mut attrDecl: xmlAttributePtr = NULL as xmlAttributePtr;
    if doc.is_null() {
        return 0 as *mut xmlChar;
    }
    if elem.is_null() {
        return 0 as *mut xmlChar;
    }
    if name.is_null() {
        return 0 as *mut xmlChar;
    }
    if value.is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*elem).ns).is_null() && !((*(*elem).ns).prefix).is_null() {
        let mut fn_0: [xmlChar; 50] = [0; 50];
        let mut fullname: *mut xmlChar = 0 as *mut xmlChar;
        fullname = xmlBuildQName(
            (*elem).name,
            (*(*elem).ns).prefix,
            fn_0.as_mut_ptr(),
            50 as std::ffi::c_int,
        );
        if fullname.is_null() {
            return 0 as *mut xmlChar;
        }
        if fullname != fn_0.as_mut_ptr() && fullname != (*elem).name as *mut xmlChar {
            xmlFree.expect("non-null function pointer")(fullname as *mut std::ffi::c_void);
        }
    }
    attrDecl = xmlGetDtdAttrDesc((*doc).intSubset as xmlDtdPtr, (*elem).name, name);
    if attrDecl.is_null() && !((*doc).extSubset).is_null() {
        attrDecl = xmlGetDtdAttrDesc((*doc).extSubset as xmlDtdPtr, (*elem).name, name);
    }
    if attrDecl.is_null() {
        return 0 as *mut xmlChar;
    }
    if (*attrDecl).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_CDATA as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    ret = xmlStrdup(value);
    if ret.is_null() {
        return 0 as *mut xmlChar;
    }
    src = value;
    dst = ret;
    while *src as std::ffi::c_int == 0x20 as std::ffi::c_int {
        src = src.offset(1);
    }
    while *src as std::ffi::c_int != 0 as std::ffi::c_int {
        if *src as std::ffi::c_int == 0x20 as std::ffi::c_int {
            while *src as std::ffi::c_int == 0x20 as std::ffi::c_int {
                src = src.offset(1);
            }
            if *src as std::ffi::c_int != 0 as std::ffi::c_int {
                let fresh14 = dst;
                dst = dst.offset(1);
                *fresh14 = 0x20 as xmlChar;
            }
        } else {
            let fresh15 = src;
            src = src.offset(1);
            let fresh16 = dst;
            dst = dst.offset(1);
            *fresh16 = *fresh15;
        }
    }
    *dst = 0 as xmlChar;
    return ret;
}
#[c2rust::src_loc = "4121:1"]
unsafe extern "C" fn xmlValidateAttributeIdCallback(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut attr: xmlAttributePtr = payload as xmlAttributePtr;
    let mut count: *mut std::ffi::c_int = data as *mut std::ffi::c_int;
    if (*attr).atype as std::ffi::c_uint == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
    {
        *count += 1;
    }
}
#[no_mangle]
#[c2rust::src_loc = "4147:1"]
pub unsafe extern "C" fn xmlValidateAttributeDecl(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut attr: xmlAttributePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut val: std::ffi::c_int = 0;
    if doc.is_null() {
        return 0 as std::ffi::c_int;
    } else if ((*doc).intSubset).is_null() && ((*doc).extSubset).is_null() {
        return 0 as std::ffi::c_int;
    }
    if attr.is_null() {
        return 1 as std::ffi::c_int;
    }
    if !((*attr).defaultValue).is_null() {
        val = xmlValidateAttributeValueInternal(doc, (*attr).atype, (*attr).defaultValue);
        if val == 0 as std::ffi::c_int {
            xmlErrValidNode(
                ctxt,
                attr as xmlNodePtr,
                XML_DTD_ATTRIBUTE_DEFAULT,
                b"Syntax of default value for attribute %s of %s is not valid\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*attr).name,
                (*attr).elem,
                NULL as *const xmlChar,
            );
        }
        ret &= val;
    }
    if (*attr).atype as std::ffi::c_uint == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
        && (*attr).def as std::ffi::c_uint
            != XML_ATTRIBUTE_IMPLIED as std::ffi::c_int as std::ffi::c_uint
        && (*attr).def as std::ffi::c_uint
            != XML_ATTRIBUTE_REQUIRED as std::ffi::c_int as std::ffi::c_uint
    {
        xmlErrValidNode(
            ctxt,
            attr as xmlNodePtr,
            XML_DTD_ID_FIXED,
            b"ID attribute %s of %s is not valid must be #IMPLIED or #REQUIRED\n\0" as *const u8
                as *const std::ffi::c_char,
            (*attr).name,
            (*attr).elem,
            NULL as *const xmlChar,
        );
        ret = 0 as std::ffi::c_int;
    }
    if (*attr).atype as std::ffi::c_uint == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
    {
        let mut nbId: std::ffi::c_int = 0;
        let mut elem: xmlElementPtr =
            xmlGetDtdElementDesc((*doc).intSubset as xmlDtdPtr, (*attr).elem);
        if !elem.is_null() {
            nbId = xmlScanIDAttributeDecl(NULL as xmlValidCtxtPtr, elem, 0 as std::ffi::c_int);
        } else {
            let mut table: xmlAttributeTablePtr = 0 as *mut xmlAttributeTable;
            nbId = 0 as std::ffi::c_int;
            if !((*doc).intSubset).is_null() {
                table = (*(*doc).intSubset).attributes as xmlAttributeTablePtr;
                xmlHashScan3(
                    table as xmlHashTablePtr,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    (*attr).elem,
                    Some(
                        xmlValidateAttributeIdCallback
                            as unsafe extern "C" fn(
                                *mut std::ffi::c_void,
                                *mut std::ffi::c_void,
                                *const xmlChar,
                            ) -> (),
                    ),
                    &mut nbId as *mut std::ffi::c_int as *mut std::ffi::c_void,
                );
            }
        }
        if nbId > 1 as std::ffi::c_int {
            xmlErrValidNodeNr(
                ctxt,
                attr as xmlNodePtr,
                XML_DTD_ID_SUBSET,
                b"Element %s has %d ID attribute defined in the internal subset : %s\n\0"
                    as *const u8 as *const std::ffi::c_char,
                (*attr).elem,
                nbId,
                (*attr).name,
            );
        } else if !((*doc).extSubset).is_null() {
            let mut extId: std::ffi::c_int = 0 as std::ffi::c_int;
            elem = xmlGetDtdElementDesc((*doc).extSubset as xmlDtdPtr, (*attr).elem);
            if !elem.is_null() {
                extId = xmlScanIDAttributeDecl(NULL as xmlValidCtxtPtr, elem, 0 as std::ffi::c_int);
            }
            if extId > 1 as std::ffi::c_int {
                xmlErrValidNodeNr(
                    ctxt,
                    attr as xmlNodePtr,
                    XML_DTD_ID_SUBSET,
                    b"Element %s has %d ID attribute defined in the external subset : %s\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    (*attr).elem,
                    extId,
                    (*attr).name,
                );
            } else if extId + nbId > 1 as std::ffi::c_int {
                xmlErrValidNode(
                    ctxt,
                    attr as xmlNodePtr,
                    XML_DTD_ID_SUBSET,
                    b"Element %s has ID attributes defined in the internal and external subset : %s\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    (*attr).elem,
                    (*attr).name,
                    NULL as *const xmlChar,
                );
            }
        }
    }
    if !((*attr).defaultValue).is_null() && !((*attr).tree).is_null() {
        let mut tree: xmlEnumerationPtr = (*attr).tree;
        while !tree.is_null() {
            if xmlStrEqual((*tree).name, (*attr).defaultValue) != 0 {
                break;
            }
            tree = (*tree).next as xmlEnumerationPtr;
        }
        if tree.is_null() {
            xmlErrValidNode(
                ctxt,
                attr as xmlNodePtr,
                XML_DTD_ATTRIBUTE_VALUE,
                b"Default value \"%s\" for attribute %s of %s is not among the enumerated set\n\0"
                    as *const u8 as *const std::ffi::c_char,
                (*attr).defaultValue,
                (*attr).name,
                (*attr).elem,
            );
            ret = 0 as std::ffi::c_int;
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4258:1"]
pub unsafe extern "C" fn xmlValidateElementDecl(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlElementPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut tst: xmlElementPtr = 0 as *mut xmlElement;
    if doc.is_null() {
        return 0 as std::ffi::c_int;
    } else if ((*doc).intSubset).is_null() && ((*doc).extSubset).is_null() {
        return 0 as std::ffi::c_int;
    }
    if elem.is_null() {
        return 1 as std::ffi::c_int;
    }
    if (*elem).etype as std::ffi::c_uint
        == XML_ELEMENT_TYPE_MIXED as std::ffi::c_int as std::ffi::c_uint
    {
        let mut cur: xmlElementContentPtr = 0 as *mut xmlElementContent;
        let mut next: xmlElementContentPtr = 0 as *mut xmlElementContent;
        let mut name: *const xmlChar = 0 as *const xmlChar;
        cur = (*elem).content;
        while !cur.is_null() {
            if (*cur).type_0 as std::ffi::c_uint
                != XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
            {
                break;
            }
            if ((*cur).c1).is_null() {
                break;
            }
            if (*(*cur).c1).type_0 as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int as std::ffi::c_uint
            {
                name = (*(*cur).c1).name;
                next = (*cur).c2 as xmlElementContentPtr;
                while !next.is_null() {
                    if (*next).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int as std::ffi::c_uint
                    {
                        if xmlStrEqual((*next).name, name) != 0
                            && xmlStrEqual((*next).prefix, (*(*cur).c1).prefix) != 0
                        {
                            if ((*(*cur).c1).prefix).is_null() {
                                xmlErrValidNode(
                                    ctxt,
                                    elem as xmlNodePtr,
                                    XML_DTD_CONTENT_ERROR,
                                    b"Definition of %s has duplicate references of %s\n\0"
                                        as *const u8
                                        as *const std::ffi::c_char,
                                    (*elem).name,
                                    name,
                                    NULL as *const xmlChar,
                                );
                            } else {
                                xmlErrValidNode(
                                    ctxt,
                                    elem as xmlNodePtr,
                                    XML_DTD_CONTENT_ERROR,
                                    b"Definition of %s has duplicate references of %s:%s\n\0"
                                        as *const u8
                                        as *const std::ffi::c_char,
                                    (*elem).name,
                                    (*(*cur).c1).prefix,
                                    name,
                                );
                            }
                            ret = 0 as std::ffi::c_int;
                        }
                        break;
                    } else {
                        if ((*next).c1).is_null() {
                            break;
                        }
                        if (*(*next).c1).type_0 as std::ffi::c_uint
                            != XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int as std::ffi::c_uint
                        {
                            break;
                        }
                        if xmlStrEqual((*(*next).c1).name, name) != 0
                            && xmlStrEqual((*(*next).c1).prefix, (*(*cur).c1).prefix) != 0
                        {
                            if ((*(*cur).c1).prefix).is_null() {
                                xmlErrValidNode(
                                    ctxt,
                                    elem as xmlNodePtr,
                                    XML_DTD_CONTENT_ERROR,
                                    b"Definition of %s has duplicate references to %s\n\0"
                                        as *const u8
                                        as *const std::ffi::c_char,
                                    (*elem).name,
                                    name,
                                    NULL as *const xmlChar,
                                );
                            } else {
                                xmlErrValidNode(
                                    ctxt,
                                    elem as xmlNodePtr,
                                    XML_DTD_CONTENT_ERROR,
                                    b"Definition of %s has duplicate references to %s:%s\n\0"
                                        as *const u8
                                        as *const std::ffi::c_char,
                                    (*elem).name,
                                    (*(*cur).c1).prefix,
                                    name,
                                );
                            }
                            ret = 0 as std::ffi::c_int;
                        }
                        next = (*next).c2 as xmlElementContentPtr;
                    }
                }
            }
            cur = (*cur).c2 as xmlElementContentPtr;
        }
    }
    tst = xmlGetDtdElementDesc((*doc).intSubset as xmlDtdPtr, (*elem).name);
    if !tst.is_null()
        && tst != elem
        && ((*tst).prefix == (*elem).prefix || xmlStrEqual((*tst).prefix, (*elem).prefix) != 0)
        && (*tst).etype as std::ffi::c_uint
            != XML_ELEMENT_TYPE_UNDEFINED as std::ffi::c_int as std::ffi::c_uint
    {
        xmlErrValidNode(
            ctxt,
            elem as xmlNodePtr,
            XML_DTD_ELEM_REDEFINED,
            b"Redefinition of element %s\n\0" as *const u8 as *const std::ffi::c_char,
            (*elem).name,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        ret = 0 as std::ffi::c_int;
    }
    tst = xmlGetDtdElementDesc((*doc).extSubset as xmlDtdPtr, (*elem).name);
    if !tst.is_null()
        && tst != elem
        && ((*tst).prefix == (*elem).prefix || xmlStrEqual((*tst).prefix, (*elem).prefix) != 0)
        && (*tst).etype as std::ffi::c_uint
            != XML_ELEMENT_TYPE_UNDEFINED as std::ffi::c_int as std::ffi::c_uint
    {
        xmlErrValidNode(
            ctxt,
            elem as xmlNodePtr,
            XML_DTD_ELEM_REDEFINED,
            b"Redefinition of element %s\n\0" as *const u8 as *const std::ffi::c_char,
            (*elem).name,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        ret = 0 as std::ffi::c_int;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4380:1"]
pub unsafe extern "C" fn xmlValidateOneAttribute(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut attr: xmlAttrPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    let mut attrDecl: xmlAttributePtr = NULL as xmlAttributePtr;
    let mut val: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    if doc.is_null() {
        return 0 as std::ffi::c_int;
    } else if ((*doc).intSubset).is_null() && ((*doc).extSubset).is_null() {
        return 0 as std::ffi::c_int;
    }
    if elem.is_null() || ((*elem).name).is_null() {
        return 0 as std::ffi::c_int;
    }
    if attr.is_null() || ((*attr).name).is_null() {
        return 0 as std::ffi::c_int;
    }
    if !((*elem).ns).is_null() && !((*(*elem).ns).prefix).is_null() {
        let mut fn_0: [xmlChar; 50] = [0; 50];
        let mut fullname: *mut xmlChar = 0 as *mut xmlChar;
        fullname = xmlBuildQName(
            (*elem).name,
            (*(*elem).ns).prefix,
            fn_0.as_mut_ptr(),
            50 as std::ffi::c_int,
        );
        if fullname.is_null() {
            return 0 as std::ffi::c_int;
        }
        if !((*attr).ns).is_null() {
            attrDecl = xmlGetDtdQAttrDesc(
                (*doc).intSubset as xmlDtdPtr,
                fullname,
                (*attr).name,
                (*(*attr).ns).prefix,
            );
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl = xmlGetDtdQAttrDesc(
                    (*doc).extSubset as xmlDtdPtr,
                    fullname,
                    (*attr).name,
                    (*(*attr).ns).prefix,
                );
            }
        } else {
            attrDecl = xmlGetDtdAttrDesc((*doc).intSubset as xmlDtdPtr, fullname, (*attr).name);
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl = xmlGetDtdAttrDesc((*doc).extSubset as xmlDtdPtr, fullname, (*attr).name);
            }
        }
        if fullname != fn_0.as_mut_ptr() && fullname != (*elem).name as *mut xmlChar {
            xmlFree.expect("non-null function pointer")(fullname as *mut std::ffi::c_void);
        }
    }
    if attrDecl.is_null() {
        if !((*attr).ns).is_null() {
            attrDecl = xmlGetDtdQAttrDesc(
                (*doc).intSubset as xmlDtdPtr,
                (*elem).name,
                (*attr).name,
                (*(*attr).ns).prefix,
            );
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl = xmlGetDtdQAttrDesc(
                    (*doc).extSubset as xmlDtdPtr,
                    (*elem).name,
                    (*attr).name,
                    (*(*attr).ns).prefix,
                );
            }
        } else {
            attrDecl = xmlGetDtdAttrDesc((*doc).intSubset as xmlDtdPtr, (*elem).name, (*attr).name);
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl =
                    xmlGetDtdAttrDesc((*doc).extSubset as xmlDtdPtr, (*elem).name, (*attr).name);
            }
        }
    }
    if attrDecl.is_null() {
        xmlErrValidNode(
            ctxt,
            elem,
            XML_DTD_UNKNOWN_ATTRIBUTE,
            b"No declaration for attribute %s of element %s\n\0" as *const u8
                as *const std::ffi::c_char,
            (*attr).name,
            (*elem).name,
            NULL as *const xmlChar,
        );
        return 0 as std::ffi::c_int;
    }
    (*attr).atype = (*attrDecl).atype;
    val = xmlValidateAttributeValueInternal(doc, (*attrDecl).atype, value);
    if val == 0 as std::ffi::c_int {
        xmlErrValidNode(
            ctxt,
            elem,
            XML_DTD_ATTRIBUTE_VALUE,
            b"Syntax of value for attribute %s of %s is not valid\n\0" as *const u8
                as *const std::ffi::c_char,
            (*attr).name,
            (*elem).name,
            NULL as *const xmlChar,
        );
        ret = 0 as std::ffi::c_int;
    }
    if (*attrDecl).def as std::ffi::c_uint
        == XML_ATTRIBUTE_FIXED as std::ffi::c_int as std::ffi::c_uint
    {
        if xmlStrEqual(value, (*attrDecl).defaultValue) == 0 {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_DTD_ATTRIBUTE_DEFAULT,
                b"Value for attribute %s of %s is different from default \"%s\"\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*attr).name,
                (*elem).name,
                (*attrDecl).defaultValue,
            );
            ret = 0 as std::ffi::c_int;
        }
    }
    if (*attrDecl).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
    {
        if (xmlAddID(ctxt, doc, value, attr)).is_null() {
            ret = 0 as std::ffi::c_int;
        }
    }
    if (*attrDecl).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_IDREF as std::ffi::c_int as std::ffi::c_uint
        || (*attrDecl).atype as std::ffi::c_uint
            == XML_ATTRIBUTE_IDREFS as std::ffi::c_int as std::ffi::c_uint
    {
        if (xmlAddRef(ctxt, doc, value, attr)).is_null() {
            ret = 0 as std::ffi::c_int;
        }
    }
    if (*attrDecl).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_NOTATION as std::ffi::c_int as std::ffi::c_uint
    {
        let mut tree: xmlEnumerationPtr = (*attrDecl).tree;
        let mut nota: xmlNotationPtr = 0 as *mut xmlNotation;
        nota = xmlGetDtdNotationDesc((*doc).intSubset as xmlDtdPtr, value);
        if nota.is_null() {
            nota = xmlGetDtdNotationDesc((*doc).extSubset as xmlDtdPtr, value);
        }
        if nota.is_null() {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_DTD_UNKNOWN_NOTATION,
                b"Value \"%s\" for attribute %s of %s is not a declared Notation\n\0" as *const u8
                    as *const std::ffi::c_char,
                value,
                (*attr).name,
                (*elem).name,
            );
            ret = 0 as std::ffi::c_int;
        }
        while !tree.is_null() {
            if xmlStrEqual((*tree).name, value) != 0 {
                break;
            }
            tree = (*tree).next as xmlEnumerationPtr;
        }
        if tree.is_null() {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_DTD_NOTATION_VALUE,
                b"Value \"%s\" for attribute %s of %s is not among the enumerated notations\n\0"
                    as *const u8 as *const std::ffi::c_char,
                value,
                (*attr).name,
                (*elem).name,
            );
            ret = 0 as std::ffi::c_int;
        }
    }
    if (*attrDecl).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_ENUMERATION as std::ffi::c_int as std::ffi::c_uint
    {
        let mut tree_0: xmlEnumerationPtr = (*attrDecl).tree;
        while !tree_0.is_null() {
            if xmlStrEqual((*tree_0).name, value) != 0 {
                break;
            }
            tree_0 = (*tree_0).next as xmlEnumerationPtr;
        }
        if tree_0.is_null() {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_DTD_ATTRIBUTE_VALUE,
                b"Value \"%s\" for attribute %s of %s is not among the enumerated set\n\0"
                    as *const u8 as *const std::ffi::c_char,
                value,
                (*attr).name,
                (*elem).name,
            );
            ret = 0 as std::ffi::c_int;
        }
    }
    if (*attrDecl).def as std::ffi::c_uint
        == XML_ATTRIBUTE_FIXED as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual((*attrDecl).defaultValue, value) == 0
    {
        xmlErrValidNode(
            ctxt,
            elem,
            XML_DTD_ATTRIBUTE_VALUE,
            b"Value for attribute %s of %s must be \"%s\"\n\0" as *const u8
                as *const std::ffi::c_char,
            (*attr).name,
            (*elem).name,
            (*attrDecl).defaultValue,
        );
        ret = 0 as std::ffi::c_int;
    }
    ret &= xmlValidateAttributeValue2(ctxt, doc, (*attr).name, (*attrDecl).atype, value);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4557:1"]
pub unsafe extern "C" fn xmlValidateOneNamespace(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut prefix: *const xmlChar,
    mut ns: xmlNsPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    let mut attrDecl: xmlAttributePtr = NULL as xmlAttributePtr;
    let mut val: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    if doc.is_null() {
        return 0 as std::ffi::c_int;
    } else if ((*doc).intSubset).is_null() && ((*doc).extSubset).is_null() {
        return 0 as std::ffi::c_int;
    }
    if elem.is_null() || ((*elem).name).is_null() {
        return 0 as std::ffi::c_int;
    }
    if ns.is_null() || ((*ns).href).is_null() {
        return 0 as std::ffi::c_int;
    }
    if !prefix.is_null() {
        let mut fn_0: [xmlChar; 50] = [0; 50];
        let mut fullname: *mut xmlChar = 0 as *mut xmlChar;
        fullname = xmlBuildQName(
            (*elem).name,
            prefix,
            fn_0.as_mut_ptr(),
            50 as std::ffi::c_int,
        );
        if fullname.is_null() {
            xmlVErrMemory(
                ctxt,
                b"Validating namespace\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
        if !((*ns).prefix).is_null() {
            attrDecl = xmlGetDtdQAttrDesc(
                (*doc).intSubset as xmlDtdPtr,
                fullname,
                (*ns).prefix,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl = xmlGetDtdQAttrDesc(
                    (*doc).extSubset as xmlDtdPtr,
                    fullname,
                    (*ns).prefix,
                    b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                );
            }
        } else {
            attrDecl = xmlGetDtdAttrDesc(
                (*doc).intSubset as xmlDtdPtr,
                fullname,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl = xmlGetDtdAttrDesc(
                    (*doc).extSubset as xmlDtdPtr,
                    fullname,
                    b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                );
            }
        }
        if fullname != fn_0.as_mut_ptr() && fullname != (*elem).name as *mut xmlChar {
            xmlFree.expect("non-null function pointer")(fullname as *mut std::ffi::c_void);
        }
    }
    if attrDecl.is_null() {
        if !((*ns).prefix).is_null() {
            attrDecl = xmlGetDtdQAttrDesc(
                (*doc).intSubset as xmlDtdPtr,
                (*elem).name,
                (*ns).prefix,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl = xmlGetDtdQAttrDesc(
                    (*doc).extSubset as xmlDtdPtr,
                    (*elem).name,
                    (*ns).prefix,
                    b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                );
            }
        } else {
            attrDecl = xmlGetDtdAttrDesc(
                (*doc).intSubset as xmlDtdPtr,
                (*elem).name,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl = xmlGetDtdAttrDesc(
                    (*doc).extSubset as xmlDtdPtr,
                    (*elem).name,
                    b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                );
            }
        }
    }
    if attrDecl.is_null() {
        if !((*ns).prefix).is_null() {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_DTD_UNKNOWN_ATTRIBUTE,
                b"No declaration for attribute xmlns:%s of element %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*ns).prefix,
                (*elem).name,
                NULL as *const xmlChar,
            );
        } else {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_DTD_UNKNOWN_ATTRIBUTE,
                b"No declaration for attribute xmlns of element %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*elem).name,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
        return 0 as std::ffi::c_int;
    }
    val = xmlValidateAttributeValueInternal(doc, (*attrDecl).atype, value);
    if val == 0 as std::ffi::c_int {
        if !((*ns).prefix).is_null() {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_DTD_INVALID_DEFAULT,
                b"Syntax of value for attribute xmlns:%s of %s is not valid\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*ns).prefix,
                (*elem).name,
                NULL as *const xmlChar,
            );
        } else {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_DTD_INVALID_DEFAULT,
                b"Syntax of value for attribute xmlns of %s is not valid\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*elem).name,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
        ret = 0 as std::ffi::c_int;
    }
    if (*attrDecl).def as std::ffi::c_uint
        == XML_ATTRIBUTE_FIXED as std::ffi::c_int as std::ffi::c_uint
    {
        if xmlStrEqual(value, (*attrDecl).defaultValue) == 0 {
            if !((*ns).prefix).is_null() {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_DTD_ATTRIBUTE_DEFAULT,
                    b"Value for attribute xmlns:%s of %s is different from default \"%s\"\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    (*ns).prefix,
                    (*elem).name,
                    (*attrDecl).defaultValue,
                );
            } else {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_DTD_ATTRIBUTE_DEFAULT,
                    b"Value for attribute xmlns of %s is different from default \"%s\"\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    (*elem).name,
                    (*attrDecl).defaultValue,
                    NULL as *const xmlChar,
                );
            }
            ret = 0 as std::ffi::c_int;
        }
    }
    if (*attrDecl).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_NOTATION as std::ffi::c_int as std::ffi::c_uint
    {
        let mut tree: xmlEnumerationPtr = (*attrDecl).tree;
        let mut nota: xmlNotationPtr = 0 as *mut xmlNotation;
        nota = xmlGetDtdNotationDesc((*doc).intSubset as xmlDtdPtr, value);
        if nota.is_null() {
            nota = xmlGetDtdNotationDesc((*doc).extSubset as xmlDtdPtr, value);
        }
        if nota.is_null() {
            if !((*ns).prefix).is_null() {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_DTD_UNKNOWN_NOTATION,
                    b"Value \"%s\" for attribute xmlns:%s of %s is not a declared Notation\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    value,
                    (*ns).prefix,
                    (*elem).name,
                );
            } else {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_DTD_UNKNOWN_NOTATION,
                    b"Value \"%s\" for attribute xmlns of %s is not a declared Notation\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    value,
                    (*elem).name,
                    NULL as *const xmlChar,
                );
            }
            ret = 0 as std::ffi::c_int;
        }
        while !tree.is_null() {
            if xmlStrEqual((*tree).name, value) != 0 {
                break;
            }
            tree = (*tree).next as xmlEnumerationPtr;
        }
        if tree.is_null() {
            if !((*ns).prefix).is_null() {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_DTD_NOTATION_VALUE,
                    b"Value \"%s\" for attribute xmlns:%s of %s is not among the enumerated notations\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    value,
                    (*ns).prefix,
                    (*elem).name,
                );
            } else {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_DTD_NOTATION_VALUE,
                    b"Value \"%s\" for attribute xmlns of %s is not among the enumerated notations\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    value,
                    (*elem).name,
                    NULL as *const xmlChar,
                );
            }
            ret = 0 as std::ffi::c_int;
        }
    }
    if (*attrDecl).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_ENUMERATION as std::ffi::c_int as std::ffi::c_uint
    {
        let mut tree_0: xmlEnumerationPtr = (*attrDecl).tree;
        while !tree_0.is_null() {
            if xmlStrEqual((*tree_0).name, value) != 0 {
                break;
            }
            tree_0 = (*tree_0).next as xmlEnumerationPtr;
        }
        if tree_0.is_null() {
            if !((*ns).prefix).is_null() {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_DTD_ATTRIBUTE_VALUE,
                    b"Value \"%s\" for attribute xmlns:%s of %s is not among the enumerated set\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    value,
                    (*ns).prefix,
                    (*elem).name,
                );
            } else {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_DTD_ATTRIBUTE_VALUE,
                    b"Value \"%s\" for attribute xmlns of %s is not among the enumerated set\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    value,
                    (*elem).name,
                    NULL as *const xmlChar,
                );
            }
            ret = 0 as std::ffi::c_int;
        }
    }
    if (*attrDecl).def as std::ffi::c_uint
        == XML_ATTRIBUTE_FIXED as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual((*attrDecl).defaultValue, value) == 0
    {
        if !((*ns).prefix).is_null() {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_DTD_ELEM_NAMESPACE,
                b"Value for attribute xmlns:%s of %s must be \"%s\"\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*ns).prefix,
                (*elem).name,
                (*attrDecl).defaultValue,
            );
        } else {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_DTD_ELEM_NAMESPACE,
                b"Value for attribute xmlns of %s must be \"%s\"\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*elem).name,
                (*attrDecl).defaultValue,
                NULL as *const xmlChar,
            );
        }
        ret = 0 as std::ffi::c_int;
    }
    if !((*ns).prefix).is_null() {
        ret &= xmlValidateAttributeValue2(ctxt, doc, (*ns).prefix, (*attrDecl).atype, value);
    } else {
        ret &= xmlValidateAttributeValue2(
            ctxt,
            doc,
            b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            (*attrDecl).atype,
            value,
        );
    }
    return ret;
}
#[c2rust::src_loc = "5180:1"]
unsafe extern "C" fn xmlSnprintfElements(
    mut buf: *mut std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut node: xmlNodePtr,
    mut glob: std::ffi::c_int,
) {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut len: std::ffi::c_int = 0;
    if node.is_null() {
        return;
    }
    if glob != 0 {
        strcat(buf, b"(\0" as *const u8 as *const std::ffi::c_char);
    }
    cur = node;
    while !cur.is_null() {
        len = strlen(buf) as std::ffi::c_int;
        if size - len < 50 as std::ffi::c_int {
            if size - len > 4 as std::ffi::c_int
                && *buf.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                    != '.' as i32
            {
                strcat(buf, b" ...\0" as *const u8 as *const std::ffi::c_char);
            }
            return;
        }
        let mut current_block_33: u64;
        match (*cur).type_0 as std::ffi::c_uint {
            1 => {
                if !((*cur).ns).is_null() && !((*(*cur).ns).prefix).is_null() {
                    if size - len < xmlStrlen((*(*cur).ns).prefix) + 10 as std::ffi::c_int {
                        if size - len > 4 as std::ffi::c_int
                            && *buf.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                                != '.' as i32
                        {
                            strcat(buf, b" ...\0" as *const u8 as *const std::ffi::c_char);
                        }
                        return;
                    }
                    strcat(buf, (*(*cur).ns).prefix as *mut std::ffi::c_char);
                    strcat(buf, b":\0" as *const u8 as *const std::ffi::c_char);
                }
                if size - len < xmlStrlen((*cur).name) + 10 as std::ffi::c_int {
                    if size - len > 4 as std::ffi::c_int
                        && *buf.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                            != '.' as i32
                    {
                        strcat(buf, b" ...\0" as *const u8 as *const std::ffi::c_char);
                    }
                    return;
                }
                strcat(buf, (*cur).name as *mut std::ffi::c_char);
                if !((*cur).next).is_null() {
                    strcat(buf, b" \0" as *const u8 as *const std::ffi::c_char);
                }
                current_block_33 = 2604890879466389055;
            }
            3 => {
                if xmlIsBlankNode(cur as *const xmlNode) != 0 {
                    current_block_33 = 2604890879466389055;
                } else {
                    current_block_33 = 15209814408312151988;
                }
            }
            4 | 5 => {
                current_block_33 = 15209814408312151988;
            }
            2 | 9 | 21 | 13 | 10 | 11 | 12 | 18 => {
                strcat(buf, b"???\0" as *const u8 as *const std::ffi::c_char);
                if !((*cur).next).is_null() {
                    strcat(buf, b" \0" as *const u8 as *const std::ffi::c_char);
                }
                current_block_33 = 2604890879466389055;
            }
            6 | 7 | 14 | 8 | 15 | 16 | 17 | 19 | 20 | _ => {
                current_block_33 = 2604890879466389055;
            }
        }
        match current_block_33 {
            15209814408312151988 => {
                strcat(buf, b"CDATA\0" as *const u8 as *const std::ffi::c_char);
                if !((*cur).next).is_null() {
                    strcat(buf, b" \0" as *const u8 as *const std::ffi::c_char);
                }
            }
            _ => {}
        }
        cur = (*cur).next as xmlNodePtr;
    }
    if glob != 0 {
        strcat(buf, b")\0" as *const u8 as *const std::ffi::c_char);
    }
}
#[c2rust::src_loc = "5268:1"]
unsafe extern "C" fn xmlValidateElementContent(
    mut ctxt: xmlValidCtxtPtr,
    mut child: xmlNodePtr,
    mut elemDecl: xmlElementPtr,
    mut warn: std::ffi::c_int,
    mut parent: xmlNodePtr,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut cont: xmlElementContentPtr = 0 as *mut xmlElementContent;
    let mut name: *const xmlChar = 0 as *const xmlChar;
    if elemDecl.is_null() || parent.is_null() || ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    cont = (*elemDecl).content;
    name = (*elemDecl).name;
    if ((*elemDecl).contModel).is_null() {
        ret = xmlValidBuildContentModel(ctxt, elemDecl);
    }
    if ((*elemDecl).contModel).is_null() {
        return -(1 as std::ffi::c_int);
    } else {
        let mut exec: xmlRegExecCtxtPtr = 0 as *mut xmlRegExecCtxt;
        if xmlRegexpIsDeterminist((*elemDecl).contModel) == 0 {
            return -(1 as std::ffi::c_int);
        }
        (*ctxt).nodeMax = 0 as std::ffi::c_int;
        (*ctxt).nodeNr = 0 as std::ffi::c_int;
        (*ctxt).nodeTab = NULL as *mut xmlNodePtr;
        exec = xmlRegNewExecCtxt(
            (*elemDecl).contModel,
            ::core::mem::transmute::<libc::intptr_t, xmlRegExecCallbacks>(NULL as libc::intptr_t),
            NULL as *mut std::ffi::c_void,
        );
        if !exec.is_null() {
            cur = child;
            loop {
                if cur.is_null() {
                    current_block = 14832935472441733737;
                    break;
                }
                match (*cur).type_0 as std::ffi::c_uint {
                    5 => {
                        if !((*cur).children).is_null() && !((*(*cur).children).children).is_null()
                        {
                            nodeVPush(ctxt, cur);
                            cur = (*(*cur).children).children as xmlNodePtr;
                            continue;
                        }
                    }
                    3 => {
                        if !(xmlIsBlankNode(cur as *const xmlNode) != 0) {
                            ret = 0 as std::ffi::c_int;
                            current_block = 1098863990377561535;
                            break;
                        }
                    }
                    4 => {
                        ret = 0 as std::ffi::c_int;
                        current_block = 1098863990377561535;
                        break;
                    }
                    1 => {
                        if !((*cur).ns).is_null() && !((*(*cur).ns).prefix).is_null() {
                            let mut fn_0: [xmlChar; 50] = [0; 50];
                            let mut fullname: *mut xmlChar = 0 as *mut xmlChar;
                            fullname = xmlBuildQName(
                                (*cur).name,
                                (*(*cur).ns).prefix,
                                fn_0.as_mut_ptr(),
                                50 as std::ffi::c_int,
                            );
                            if fullname.is_null() {
                                ret = -(1 as std::ffi::c_int);
                                current_block = 1098863990377561535;
                                break;
                            } else {
                                ret = xmlRegExecPushString(
                                    exec,
                                    fullname,
                                    NULL as *mut std::ffi::c_void,
                                );
                                if fullname != fn_0.as_mut_ptr()
                                    && fullname != (*cur).name as *mut xmlChar
                                {
                                    xmlFree.expect("non-null function pointer")(
                                        fullname as *mut std::ffi::c_void,
                                    );
                                }
                            }
                        } else {
                            ret = xmlRegExecPushString(
                                exec,
                                (*cur).name,
                                NULL as *mut std::ffi::c_void,
                            );
                        }
                    }
                    _ => {}
                }
                cur = (*cur).next as xmlNodePtr;
                while cur.is_null() {
                    cur = nodeVPop(ctxt);
                    if cur.is_null() {
                        break;
                    }
                    cur = (*cur).next as xmlNodePtr;
                }
            }
            match current_block {
                14832935472441733737 => {
                    ret = xmlRegExecPushString(
                        exec,
                        NULL as *const xmlChar,
                        NULL as *mut std::ffi::c_void,
                    );
                }
                _ => {}
            }
            xmlRegFreeExecCtxt(exec);
        }
        if warn != 0 && (ret != 1 as std::ffi::c_int && ret != -(3 as std::ffi::c_int)) {
            if !ctxt.is_null() {
                let mut expr: [std::ffi::c_char; 5000] = [0; 5000];
                let mut list: [std::ffi::c_char; 5000] = [0; 5000];
                expr[0 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
                xmlSnprintfElementContent(
                    &mut *expr.as_mut_ptr().offset(0 as std::ffi::c_int as isize),
                    5000 as std::ffi::c_int,
                    cont,
                    1 as std::ffi::c_int,
                );
                list[0 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
                xmlSnprintfElements(
                    &mut *list.as_mut_ptr().offset(0 as std::ffi::c_int as isize),
                    5000 as std::ffi::c_int,
                    child,
                    1 as std::ffi::c_int,
                );
                if !name.is_null() {
                    xmlErrValidNode(
                        ctxt,
                        parent,
                        XML_DTD_CONTENT_MODEL,
                        b"Element %s content does not follow the DTD, expecting %s, got %s\n\0"
                            as *const u8 as *const std::ffi::c_char,
                        name,
                        expr.as_mut_ptr() as *mut xmlChar,
                        list.as_mut_ptr() as *mut xmlChar,
                    );
                } else {
                    xmlErrValidNode(
                        ctxt,
                        parent,
                        XML_DTD_CONTENT_MODEL,
                        b"Element content does not follow the DTD, expecting %s, got %s\n\0"
                            as *const u8 as *const std::ffi::c_char,
                        expr.as_mut_ptr() as *mut xmlChar,
                        list.as_mut_ptr() as *mut xmlChar,
                        NULL as *const xmlChar,
                    );
                }
            } else if !name.is_null() {
                xmlErrValidNode(
                    ctxt,
                    parent,
                    XML_DTD_CONTENT_MODEL,
                    b"Element %s content does not follow the DTD\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            } else {
                xmlErrValidNode(
                    ctxt,
                    parent,
                    XML_DTD_CONTENT_MODEL,
                    b"Element content does not follow the DTD\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            ret = 0 as std::ffi::c_int;
        }
        if ret == -(3 as std::ffi::c_int) {
            ret = 1 as std::ffi::c_int;
        }
        (*ctxt).nodeMax = 0 as std::ffi::c_int;
        (*ctxt).nodeNr = 0 as std::ffi::c_int;
        if !((*ctxt).nodeTab).is_null() {
            xmlFree.expect("non-null function pointer")((*ctxt).nodeTab as *mut std::ffi::c_void);
            (*ctxt).nodeTab = NULL as *mut xmlNodePtr;
        }
        return ret;
    };
}
#[c2rust::src_loc = "5554:1"]
unsafe extern "C" fn xmlValidateOneCdataElement(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut child: xmlNodePtr = 0 as *mut xmlNode;
    if ctxt.is_null()
        || doc.is_null()
        || elem.is_null()
        || (*elem).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    child = (*elem).children as xmlNodePtr;
    cur = child;
    while !cur.is_null() {
        match (*cur).type_0 as std::ffi::c_uint {
            5 => {
                if !((*cur).children).is_null() && !((*(*cur).children).children).is_null() {
                    nodeVPush(ctxt, cur);
                    cur = (*(*cur).children).children as xmlNodePtr;
                    continue;
                }
            }
            8 | 7 | 3 | 4 => {}
            _ => {
                ret = 0 as std::ffi::c_int;
                break;
            }
        }
        cur = (*cur).next as xmlNodePtr;
        while cur.is_null() {
            cur = nodeVPop(ctxt);
            if cur.is_null() {
                break;
            }
            cur = (*cur).next as xmlNodePtr;
        }
    }
    (*ctxt).nodeMax = 0 as std::ffi::c_int;
    (*ctxt).nodeNr = 0 as std::ffi::c_int;
    if !((*ctxt).nodeTab).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).nodeTab as *mut std::ffi::c_void);
        (*ctxt).nodeTab = NULL as *mut xmlNodePtr;
    }
    return ret;
}
#[c2rust::src_loc = "5621:1"]
unsafe extern "C" fn xmlValidateCheckMixed(
    mut ctxt: xmlValidCtxtPtr,
    mut cont: xmlElementContentPtr,
    mut qname: *const xmlChar,
) -> std::ffi::c_int {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut plen: std::ffi::c_int = 0;
    name = xmlSplitQName3(qname, &mut plen);
    if name.is_null() {
        while !cont.is_null() {
            if (*cont).type_0 as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int as std::ffi::c_uint
            {
                if ((*cont).prefix).is_null() && xmlStrEqual((*cont).name, qname) != 0 {
                    return 1 as std::ffi::c_int;
                }
            } else if (*cont).type_0 as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                && !((*cont).c1).is_null()
                && (*(*cont).c1).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int as std::ffi::c_uint
            {
                if ((*(*cont).c1).prefix).is_null() && xmlStrEqual((*(*cont).c1).name, qname) != 0 {
                    return 1 as std::ffi::c_int;
                }
            } else if (*cont).type_0 as std::ffi::c_uint
                != XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                || ((*cont).c1).is_null()
                || (*(*cont).c1).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_CONTENT_PCDATA as std::ffi::c_int as std::ffi::c_uint
            {
                xmlErrValid(
                    NULL as xmlValidCtxtPtr,
                    XML_DTD_MIXED_CORRUPT,
                    b"Internal: MIXED struct corrupted\n\0" as *const u8 as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
                break;
            }
            cont = (*cont).c2 as xmlElementContentPtr;
        }
    } else {
        while !cont.is_null() {
            if (*cont).type_0 as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*cont).prefix).is_null()
                    && xmlStrncmp((*cont).prefix, qname, plen) == 0 as std::ffi::c_int
                    && xmlStrEqual((*cont).name, name) != 0
                {
                    return 1 as std::ffi::c_int;
                }
            } else if (*cont).type_0 as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                && !((*cont).c1).is_null()
                && (*(*cont).c1).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*(*cont).c1).prefix).is_null()
                    && xmlStrncmp((*(*cont).c1).prefix, qname, plen) == 0 as std::ffi::c_int
                    && xmlStrEqual((*(*cont).c1).name, name) != 0
                {
                    return 1 as std::ffi::c_int;
                }
            } else if (*cont).type_0 as std::ffi::c_uint
                != XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
                || ((*cont).c1).is_null()
                || (*(*cont).c1).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_CONTENT_PCDATA as std::ffi::c_int as std::ffi::c_uint
            {
                xmlErrValid(
                    ctxt,
                    XML_DTD_MIXED_CORRUPT,
                    b"Internal: MIXED struct corrupted\n\0" as *const u8 as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
                break;
            }
            cont = (*cont).c2 as xmlElementContentPtr;
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "5689:1"]
unsafe extern "C" fn xmlValidGetElemDecl(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut extsubset: *mut std::ffi::c_int,
) -> xmlElementPtr {
    let mut elemDecl: xmlElementPtr = NULL as xmlElementPtr;
    let mut prefix: *const xmlChar = NULL as *const xmlChar;
    if ctxt.is_null() || doc.is_null() || elem.is_null() || ((*elem).name).is_null() {
        return 0 as xmlElementPtr;
    }
    if !extsubset.is_null() {
        *extsubset = 0 as std::ffi::c_int;
    }
    if !((*elem).ns).is_null() && !((*(*elem).ns).prefix).is_null() {
        prefix = (*(*elem).ns).prefix;
    }
    if !prefix.is_null() {
        elemDecl = xmlGetDtdQElementDesc((*doc).intSubset as xmlDtdPtr, (*elem).name, prefix);
        if elemDecl.is_null() && !((*doc).extSubset).is_null() {
            elemDecl = xmlGetDtdQElementDesc((*doc).extSubset as xmlDtdPtr, (*elem).name, prefix);
            if !elemDecl.is_null() && !extsubset.is_null() {
                *extsubset = 1 as std::ffi::c_int;
            }
        }
    }
    if elemDecl.is_null() {
        elemDecl = xmlGetDtdElementDesc((*doc).intSubset as xmlDtdPtr, (*elem).name);
        if elemDecl.is_null() && !((*doc).extSubset).is_null() {
            elemDecl = xmlGetDtdElementDesc((*doc).extSubset as xmlDtdPtr, (*elem).name);
            if !elemDecl.is_null() && !extsubset.is_null() {
                *extsubset = 1 as std::ffi::c_int;
            }
        }
    }
    if elemDecl.is_null() {
        xmlErrValidNode(
            ctxt,
            elem,
            XML_DTD_UNKNOWN_ELEM,
            b"No declaration for element %s\n\0" as *const u8 as *const std::ffi::c_char,
            (*elem).name,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
    }
    return elemDecl;
}
#[no_mangle]
#[c2rust::src_loc = "5752:1"]
pub unsafe extern "C" fn xmlValidatePushElement(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut qname: *const xmlChar,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut eDecl: xmlElementPtr = 0 as *mut xmlElement;
    let mut extsubset: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).vstateNr > 0 as std::ffi::c_int && !((*ctxt).vstate).is_null() {
        let mut state: xmlValidStatePtr = (*ctxt).vstate as xmlValidStatePtr;
        let mut elemDecl: xmlElementPtr = 0 as *mut xmlElement;
        if !((*state).elemDecl).is_null() {
            elemDecl = (*state).elemDecl;
            match (*elemDecl).etype as std::ffi::c_uint {
                0 => {
                    ret = 0 as std::ffi::c_int;
                }
                1 => {
                    xmlErrValidNode(
                        ctxt,
                        (*state).node,
                        XML_DTD_NOT_EMPTY,
                        b"Element %s was declared EMPTY this one has content\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*(*state).node).name,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                    ret = 0 as std::ffi::c_int;
                }
                3 => {
                    if !((*elemDecl).content).is_null()
                        && (*(*elemDecl).content).type_0 as std::ffi::c_uint
                            == XML_ELEMENT_CONTENT_PCDATA as std::ffi::c_int as std::ffi::c_uint
                    {
                        xmlErrValidNode(
                            ctxt,
                            (*state).node,
                            XML_DTD_NOT_PCDATA,
                            b"Element %s was declared #PCDATA but contains non text nodes\n\0"
                                as *const u8 as *const std::ffi::c_char,
                            (*(*state).node).name,
                            NULL as *const xmlChar,
                            NULL as *const xmlChar,
                        );
                        ret = 0 as std::ffi::c_int;
                    } else {
                        ret = xmlValidateCheckMixed(ctxt, (*elemDecl).content, qname);
                        if ret != 1 as std::ffi::c_int {
                            xmlErrValidNode(
                                ctxt,
                                (*state).node,
                                XML_DTD_INVALID_CHILD,
                                b"Element %s is not declared in %s list of possible children\n\0"
                                    as *const u8
                                    as *const std::ffi::c_char,
                                qname,
                                (*(*state).node).name,
                                NULL as *const xmlChar,
                            );
                        }
                    }
                }
                4 => {
                    if !((*state).exec).is_null() {
                        ret = xmlRegExecPushString(
                            (*state).exec,
                            qname,
                            NULL as *mut std::ffi::c_void,
                        );
                        if ret < 0 as std::ffi::c_int {
                            xmlErrValidNode(
                                ctxt,
                                (*state).node,
                                XML_DTD_CONTENT_MODEL,
                                b"Element %s content does not follow the DTD, Misplaced %s\n\0"
                                    as *const u8
                                    as *const std::ffi::c_char,
                                (*(*state).node).name,
                                qname,
                                NULL as *const xmlChar,
                            );
                            ret = 0 as std::ffi::c_int;
                        } else {
                            ret = 1 as std::ffi::c_int;
                        }
                    }
                }
                2 | _ => {}
            }
        }
    }
    eDecl = xmlValidGetElemDecl(ctxt, doc, elem, &mut extsubset);
    vstateVPush(ctxt, eDecl, elem);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5845:1"]
pub unsafe extern "C" fn xmlValidatePushCData(
    mut ctxt: xmlValidCtxtPtr,
    mut data: *const xmlChar,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if len <= 0 as std::ffi::c_int {
        return ret;
    }
    if (*ctxt).vstateNr > 0 as std::ffi::c_int && !((*ctxt).vstate).is_null() {
        let mut state: xmlValidStatePtr = (*ctxt).vstate as xmlValidStatePtr;
        let mut elemDecl: xmlElementPtr = 0 as *mut xmlElement;
        if !((*state).elemDecl).is_null() {
            elemDecl = (*state).elemDecl;
            match (*elemDecl).etype as std::ffi::c_uint {
                0 => {
                    current_block = 847630098547818732;
                    match current_block {
                        847630098547818732 => {
                            ret = 0 as std::ffi::c_int;
                        }
                        5036884016901711005 => {
                            if len > 0 as std::ffi::c_int {
                                let mut i: std::ffi::c_int = 0;
                                i = 0 as std::ffi::c_int;
                                while i < len {
                                    if !(*data.offset(i as isize) as std::ffi::c_int
                                        == 0x20 as std::ffi::c_int
                                        || 0x9 as std::ffi::c_int
                                            <= *data.offset(i as isize) as std::ffi::c_int
                                            && *data.offset(i as isize) as std::ffi::c_int
                                                <= 0xa as std::ffi::c_int
                                        || *data.offset(i as isize) as std::ffi::c_int
                                            == 0xd as std::ffi::c_int)
                                    {
                                        xmlErrValidNode(
                                            ctxt,
                                            (*state).node,
                                            XML_DTD_CONTENT_MODEL,
                                            b"Element %s content does not follow the DTD, Text not allowed\n\0"
                                                as *const u8 as *const std::ffi::c_char,
                                            (*(*state).node).name,
                                            NULL as *const xmlChar,
                                            NULL as *const xmlChar,
                                        );
                                        ret = 0 as std::ffi::c_int;
                                        break;
                                    } else {
                                        i += 1;
                                    }
                                }
                            }
                        }
                        _ => {
                            xmlErrValidNode(
                                ctxt,
                                (*state).node,
                                XML_DTD_NOT_EMPTY,
                                b"Element %s was declared EMPTY this one has content\n\0"
                                    as *const u8
                                    as *const std::ffi::c_char,
                                (*(*state).node).name,
                                NULL as *const xmlChar,
                                NULL as *const xmlChar,
                            );
                            ret = 0 as std::ffi::c_int;
                        }
                    }
                }
                1 => {
                    current_block = 8045860180252611482;
                    match current_block {
                        847630098547818732 => {
                            ret = 0 as std::ffi::c_int;
                        }
                        5036884016901711005 => {
                            if len > 0 as std::ffi::c_int {
                                let mut i: std::ffi::c_int = 0;
                                i = 0 as std::ffi::c_int;
                                while i < len {
                                    if !(*data.offset(i as isize) as std::ffi::c_int
                                        == 0x20 as std::ffi::c_int
                                        || 0x9 as std::ffi::c_int
                                            <= *data.offset(i as isize) as std::ffi::c_int
                                            && *data.offset(i as isize) as std::ffi::c_int
                                                <= 0xa as std::ffi::c_int
                                        || *data.offset(i as isize) as std::ffi::c_int
                                            == 0xd as std::ffi::c_int)
                                    {
                                        xmlErrValidNode(
                                            ctxt,
                                            (*state).node,
                                            XML_DTD_CONTENT_MODEL,
                                            b"Element %s content does not follow the DTD, Text not allowed\n\0"
                                                as *const u8 as *const std::ffi::c_char,
                                            (*(*state).node).name,
                                            NULL as *const xmlChar,
                                            NULL as *const xmlChar,
                                        );
                                        ret = 0 as std::ffi::c_int;
                                        break;
                                    } else {
                                        i += 1;
                                    }
                                }
                            }
                        }
                        _ => {
                            xmlErrValidNode(
                                ctxt,
                                (*state).node,
                                XML_DTD_NOT_EMPTY,
                                b"Element %s was declared EMPTY this one has content\n\0"
                                    as *const u8
                                    as *const std::ffi::c_char,
                                (*(*state).node).name,
                                NULL as *const xmlChar,
                                NULL as *const xmlChar,
                            );
                            ret = 0 as std::ffi::c_int;
                        }
                    }
                }
                4 => {
                    current_block = 5036884016901711005;
                    match current_block {
                        847630098547818732 => {
                            ret = 0 as std::ffi::c_int;
                        }
                        5036884016901711005 => {
                            if len > 0 as std::ffi::c_int {
                                let mut i: std::ffi::c_int = 0;
                                i = 0 as std::ffi::c_int;
                                while i < len {
                                    if !(*data.offset(i as isize) as std::ffi::c_int
                                        == 0x20 as std::ffi::c_int
                                        || 0x9 as std::ffi::c_int
                                            <= *data.offset(i as isize) as std::ffi::c_int
                                            && *data.offset(i as isize) as std::ffi::c_int
                                                <= 0xa as std::ffi::c_int
                                        || *data.offset(i as isize) as std::ffi::c_int
                                            == 0xd as std::ffi::c_int)
                                    {
                                        xmlErrValidNode(
                                            ctxt,
                                            (*state).node,
                                            XML_DTD_CONTENT_MODEL,
                                            b"Element %s content does not follow the DTD, Text not allowed\n\0"
                                                as *const u8 as *const std::ffi::c_char,
                                            (*(*state).node).name,
                                            NULL as *const xmlChar,
                                            NULL as *const xmlChar,
                                        );
                                        ret = 0 as std::ffi::c_int;
                                        break;
                                    } else {
                                        i += 1;
                                    }
                                }
                            }
                        }
                        _ => {
                            xmlErrValidNode(
                                ctxt,
                                (*state).node,
                                XML_DTD_NOT_EMPTY,
                                b"Element %s was declared EMPTY this one has content\n\0"
                                    as *const u8
                                    as *const std::ffi::c_char,
                                (*(*state).node).name,
                                NULL as *const xmlChar,
                                NULL as *const xmlChar,
                            );
                            ret = 0 as std::ffi::c_int;
                        }
                    }
                }
                2 | 3 | _ => {}
            }
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5919:1"]
pub unsafe extern "C" fn xmlValidatePopElement(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut qname: *const xmlChar,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).vstateNr > 0 as std::ffi::c_int && !((*ctxt).vstate).is_null() {
        let mut state: xmlValidStatePtr = (*ctxt).vstate as xmlValidStatePtr;
        let mut elemDecl: xmlElementPtr = 0 as *mut xmlElement;
        if !((*state).elemDecl).is_null() {
            elemDecl = (*state).elemDecl;
            if (*elemDecl).etype as std::ffi::c_uint
                == XML_ELEMENT_TYPE_ELEMENT as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*state).exec).is_null() {
                    ret = xmlRegExecPushString(
                        (*state).exec,
                        NULL as *const xmlChar,
                        NULL as *mut std::ffi::c_void,
                    );
                    if ret == 0 as std::ffi::c_int {
                        xmlErrValidNode(
                            ctxt,
                            (*state).node,
                            XML_DTD_CONTENT_MODEL,
                            b"Element %s content does not follow the DTD, Expecting more child\n\0"
                                as *const u8 as *const std::ffi::c_char,
                            (*(*state).node).name,
                            NULL as *const xmlChar,
                            NULL as *const xmlChar,
                        );
                    } else {
                        ret = 1 as std::ffi::c_int;
                    }
                }
            }
        }
        vstateVPop(ctxt);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5980:1"]
pub unsafe extern "C" fn xmlValidateOneElement(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut elemDecl: xmlElementPtr = NULL as xmlElementPtr;
    let mut cont: xmlElementContentPtr = 0 as *mut xmlElementContent;
    let mut attr: xmlAttributePtr = 0 as *mut xmlAttribute;
    let mut child: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut tmp: std::ffi::c_int = 0;
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut extsubset: std::ffi::c_int = 0 as std::ffi::c_int;
    if doc.is_null() {
        return 0 as std::ffi::c_int;
    } else if ((*doc).intSubset).is_null() && ((*doc).extSubset).is_null() {
        return 0 as std::ffi::c_int;
    }
    if elem.is_null() {
        return 0 as std::ffi::c_int;
    }
    match (*elem).type_0 as std::ffi::c_uint {
        2 => {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_ERR_INTERNAL_ERROR,
                b"Attribute element not expected\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            return 0 as std::ffi::c_int;
        }
        3 => {
            if !((*elem).children).is_null() {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_ERR_INTERNAL_ERROR,
                    b"Text element has children !\n\0" as *const u8 as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
                return 0 as std::ffi::c_int;
            }
            if !((*elem).ns).is_null() {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_ERR_INTERNAL_ERROR,
                    b"Text element has namespace !\n\0" as *const u8 as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
                return 0 as std::ffi::c_int;
            }
            if ((*elem).content).is_null() {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_ERR_INTERNAL_ERROR,
                    b"Text element has no content !\n\0" as *const u8 as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
                return 0 as std::ffi::c_int;
            }
            return 1 as std::ffi::c_int;
        }
        19 | 20 => return 1 as std::ffi::c_int,
        4 | 5 | 7 | 8 => return 1 as std::ffi::c_int,
        6 => {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_ERR_INTERNAL_ERROR,
                b"Entity element not expected\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            return 0 as std::ffi::c_int;
        }
        12 => {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_ERR_INTERNAL_ERROR,
                b"Notation element not expected\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            return 0 as std::ffi::c_int;
        }
        9 | 10 | 11 => {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_ERR_INTERNAL_ERROR,
                b"Document element not expected\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            return 0 as std::ffi::c_int;
        }
        13 => {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_ERR_INTERNAL_ERROR,
                b"HTML Document not expected\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            return 0 as std::ffi::c_int;
        }
        1 => {}
        _ => {
            xmlErrValidNode(
                ctxt,
                elem,
                XML_ERR_INTERNAL_ERROR,
                b"unknown element type\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            return 0 as std::ffi::c_int;
        }
    }
    elemDecl = xmlValidGetElemDecl(ctxt, doc, elem, &mut extsubset);
    if elemDecl.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).vstateNr == 0 as std::ffi::c_int {
        match (*elemDecl).etype as std::ffi::c_uint {
            0 => {
                xmlErrValidNode(
                    ctxt,
                    elem,
                    XML_DTD_UNKNOWN_ELEM,
                    b"No declaration for element %s\n\0" as *const u8 as *const std::ffi::c_char,
                    (*elem).name,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
                return 0 as std::ffi::c_int;
            }
            1 => {
                if !((*elem).children).is_null() {
                    xmlErrValidNode(
                        ctxt,
                        elem,
                        XML_DTD_NOT_EMPTY,
                        b"Element %s was declared EMPTY this one has content\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*elem).name,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                    ret = 0 as std::ffi::c_int;
                }
            }
            3 => {
                if !((*elemDecl).content).is_null()
                    && (*(*elemDecl).content).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_PCDATA as std::ffi::c_int as std::ffi::c_uint
                {
                    ret = xmlValidateOneCdataElement(ctxt, doc, elem);
                    if ret == 0 {
                        xmlErrValidNode(
                            ctxt,
                            elem,
                            XML_DTD_NOT_PCDATA,
                            b"Element %s was declared #PCDATA but contains non text nodes\n\0"
                                as *const u8 as *const std::ffi::c_char,
                            (*elem).name,
                            NULL as *const xmlChar,
                            NULL as *const xmlChar,
                        );
                    }
                } else {
                    child = (*elem).children as xmlNodePtr;
                    while !child.is_null() {
                        let mut current_block_66: u64;
                        if (*child).type_0 as std::ffi::c_uint
                            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            name = (*child).name;
                            if !((*child).ns).is_null() && !((*(*child).ns).prefix).is_null() {
                                let mut fn_0: [xmlChar; 50] = [0; 50];
                                let mut fullname: *mut xmlChar = 0 as *mut xmlChar;
                                fullname = xmlBuildQName(
                                    (*child).name,
                                    (*(*child).ns).prefix,
                                    fn_0.as_mut_ptr(),
                                    50 as std::ffi::c_int,
                                );
                                if fullname.is_null() {
                                    return 0 as std::ffi::c_int;
                                }
                                cont = (*elemDecl).content;
                                while !cont.is_null() {
                                    if (*cont).type_0 as std::ffi::c_uint
                                        == XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int
                                            as std::ffi::c_uint
                                    {
                                        if xmlStrEqual((*cont).name, fullname) != 0 {
                                            break;
                                        }
                                    } else if (*cont).type_0 as std::ffi::c_uint
                                        == XML_ELEMENT_CONTENT_OR as std::ffi::c_int
                                            as std::ffi::c_uint
                                        && !((*cont).c1).is_null()
                                        && (*(*cont).c1).type_0 as std::ffi::c_uint
                                            == XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int
                                                as std::ffi::c_uint
                                    {
                                        if xmlStrEqual((*(*cont).c1).name, fullname) != 0 {
                                            break;
                                        }
                                    } else if (*cont).type_0 as std::ffi::c_uint
                                        != XML_ELEMENT_CONTENT_OR as std::ffi::c_int
                                            as std::ffi::c_uint
                                        || ((*cont).c1).is_null()
                                        || (*(*cont).c1).type_0 as std::ffi::c_uint
                                            != XML_ELEMENT_CONTENT_PCDATA as std::ffi::c_int
                                                as std::ffi::c_uint
                                    {
                                        xmlErrValid(
                                            NULL as xmlValidCtxtPtr,
                                            XML_DTD_MIXED_CORRUPT,
                                            b"Internal: MIXED struct corrupted\n\0" as *const u8
                                                as *const std::ffi::c_char,
                                            NULL as *const std::ffi::c_char,
                                        );
                                        break;
                                    }
                                    cont = (*cont).c2 as xmlElementContentPtr;
                                }
                                if fullname != fn_0.as_mut_ptr()
                                    && fullname != (*child).name as *mut xmlChar
                                {
                                    xmlFree.expect("non-null function pointer")(
                                        fullname as *mut std::ffi::c_void,
                                    );
                                }
                                if !cont.is_null() {
                                    current_block_66 = 1982475521264069415;
                                } else {
                                    current_block_66 = 3580086814630675314;
                                }
                            } else {
                                current_block_66 = 3580086814630675314;
                            }
                            match current_block_66 {
                                1982475521264069415 => {}
                                _ => {
                                    cont = (*elemDecl).content;
                                    while !cont.is_null() {
                                        if (*cont).type_0 as std::ffi::c_uint
                                            == XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int
                                                as std::ffi::c_uint
                                        {
                                            if xmlStrEqual((*cont).name, name) != 0 {
                                                break;
                                            }
                                        } else if (*cont).type_0 as std::ffi::c_uint
                                            == XML_ELEMENT_CONTENT_OR as std::ffi::c_int
                                                as std::ffi::c_uint
                                            && !((*cont).c1).is_null()
                                            && (*(*cont).c1).type_0 as std::ffi::c_uint
                                                == XML_ELEMENT_CONTENT_ELEMENT as std::ffi::c_int
                                                    as std::ffi::c_uint
                                        {
                                            if xmlStrEqual((*(*cont).c1).name, name) != 0 {
                                                break;
                                            }
                                        } else if (*cont).type_0 as std::ffi::c_uint
                                            != XML_ELEMENT_CONTENT_OR as std::ffi::c_int
                                                as std::ffi::c_uint
                                            || ((*cont).c1).is_null()
                                            || (*(*cont).c1).type_0 as std::ffi::c_uint
                                                != XML_ELEMENT_CONTENT_PCDATA as std::ffi::c_int
                                                    as std::ffi::c_uint
                                        {
                                            xmlErrValid(
                                                ctxt,
                                                XML_DTD_MIXED_CORRUPT,
                                                b"Internal: MIXED struct corrupted\n\0" as *const u8
                                                    as *const std::ffi::c_char,
                                                NULL as *const std::ffi::c_char,
                                            );
                                            break;
                                        }
                                        cont = (*cont).c2 as xmlElementContentPtr;
                                    }
                                    if cont.is_null() {
                                        xmlErrValidNode(
                                            ctxt,
                                            elem,
                                            XML_DTD_INVALID_CHILD,
                                            b"Element %s is not declared in %s list of possible children\n\0"
                                                as *const u8 as *const std::ffi::c_char,
                                            name,
                                            (*elem).name,
                                            NULL as *const xmlChar,
                                        );
                                        ret = 0 as std::ffi::c_int;
                                    }
                                }
                            }
                        }
                        child = (*child).next as xmlNodePtr;
                    }
                }
            }
            4 => {
                if (*doc).standalone == 1 as std::ffi::c_int && extsubset == 1 as std::ffi::c_int {
                    child = (*elem).children as xmlNodePtr;
                    while !child.is_null() {
                        if (*child).type_0 as std::ffi::c_uint
                            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            let mut content: *const xmlChar = (*child).content;
                            while *content as std::ffi::c_int == 0x20 as std::ffi::c_int
                                || 0x9 as std::ffi::c_int <= *content as std::ffi::c_int
                                    && *content as std::ffi::c_int <= 0xa as std::ffi::c_int
                                || *content as std::ffi::c_int == 0xd as std::ffi::c_int
                            {
                                content = content.offset(1);
                            }
                            if *content as std::ffi::c_int == 0 as std::ffi::c_int {
                                xmlErrValidNode(
                                    ctxt,
                                    elem,
                                    XML_DTD_STANDALONE_WHITE_SPACE,
                                    b"standalone: %s declared in the external subset contains white spaces nodes\n\0"
                                        as *const u8 as *const std::ffi::c_char,
                                    (*elem).name,
                                    NULL as *const xmlChar,
                                    NULL as *const xmlChar,
                                );
                                ret = 0 as std::ffi::c_int;
                                break;
                            }
                        }
                        child = (*child).next as xmlNodePtr;
                    }
                }
                child = (*elem).children as xmlNodePtr;
                cont = (*elemDecl).content;
                tmp = xmlValidateElementContent(ctxt, child, elemDecl, 1 as std::ffi::c_int, elem);
                if tmp <= 0 as std::ffi::c_int {
                    ret = tmp;
                }
            }
            2 | _ => {}
        }
    }
    attr = (*elemDecl).attributes;
    while !attr.is_null() {
        if (*attr).def as std::ffi::c_uint
            == XML_ATTRIBUTE_REQUIRED as std::ffi::c_int as std::ffi::c_uint
        {
            let mut qualified: std::ffi::c_int = -(1 as std::ffi::c_int);
            if ((*attr).prefix).is_null()
                && xmlStrEqual(
                    (*attr).name,
                    b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
            {
                let mut ns: xmlNsPtr = 0 as *mut xmlNs;
                ns = (*elem).nsDef as xmlNsPtr;
                loop {
                    if ns.is_null() {
                        current_block = 17336970397495664729;
                        break;
                    }
                    if ((*ns).prefix).is_null() {
                        current_block = 16687699703083055606;
                        break;
                    }
                    ns = (*ns).next as xmlNsPtr;
                }
            } else if xmlStrEqual(
                (*attr).prefix,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                let mut ns_0: xmlNsPtr = 0 as *mut xmlNs;
                ns_0 = (*elem).nsDef as xmlNsPtr;
                loop {
                    if ns_0.is_null() {
                        current_block = 17336970397495664729;
                        break;
                    }
                    if xmlStrEqual((*attr).name, (*ns_0).prefix) != 0 {
                        current_block = 16687699703083055606;
                        break;
                    }
                    ns_0 = (*ns_0).next as xmlNsPtr;
                }
            } else {
                let mut attrib: xmlAttrPtr = 0 as *mut xmlAttr;
                attrib = (*elem).properties as xmlAttrPtr;
                loop {
                    if attrib.is_null() {
                        current_block = 17336970397495664729;
                        break;
                    }
                    if xmlStrEqual((*attrib).name, (*attr).name) != 0 {
                        if ((*attr).prefix).is_null() {
                            current_block = 16687699703083055606;
                            break;
                        }
                        let mut nameSpace: xmlNsPtr = (*attrib).ns as xmlNsPtr;
                        if nameSpace.is_null() {
                            nameSpace = (*elem).ns as xmlNsPtr;
                        }
                        if nameSpace.is_null() {
                            if qualified < 0 as std::ffi::c_int {
                                qualified = 0 as std::ffi::c_int;
                            }
                        } else {
                            if !(xmlStrEqual((*nameSpace).prefix, (*attr).prefix) == 0) {
                                current_block = 16687699703083055606;
                                break;
                            }
                            if qualified < 1 as std::ffi::c_int {
                                qualified = 1 as std::ffi::c_int;
                            }
                        }
                    }
                    attrib = (*attrib).next as xmlAttrPtr;
                }
            }
            match current_block {
                16687699703083055606 => {}
                _ => {
                    if qualified == -(1 as std::ffi::c_int) {
                        if ((*attr).prefix).is_null() {
                            xmlErrValidNode(
                                ctxt,
                                elem,
                                XML_DTD_MISSING_ATTRIBUTE,
                                b"Element %s does not carry attribute %s\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                (*elem).name,
                                (*attr).name,
                                NULL as *const xmlChar,
                            );
                            ret = 0 as std::ffi::c_int;
                        } else {
                            xmlErrValidNode(
                                ctxt,
                                elem,
                                XML_DTD_MISSING_ATTRIBUTE,
                                b"Element %s does not carry attribute %s:%s\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                (*elem).name,
                                (*attr).prefix,
                                (*attr).name,
                            );
                            ret = 0 as std::ffi::c_int;
                        }
                    } else if qualified == 0 as std::ffi::c_int {
                        xmlErrValidWarning(
                            ctxt,
                            elem,
                            XML_DTD_NO_PREFIX,
                            b"Element %s required attribute %s:%s has no prefix\n\0" as *const u8
                                as *const std::ffi::c_char,
                            (*elem).name,
                            (*attr).prefix,
                            (*attr).name,
                        );
                    } else if qualified == 1 as std::ffi::c_int {
                        xmlErrValidWarning(
                            ctxt,
                            elem,
                            XML_DTD_DIFFERENT_PREFIX,
                            b"Element %s required attribute %s:%s has different prefix\n\0"
                                as *const u8 as *const std::ffi::c_char,
                            (*elem).name,
                            (*attr).prefix,
                            (*attr).name,
                        );
                    }
                }
            }
        } else if (*attr).def as std::ffi::c_uint
            == XML_ATTRIBUTE_FIXED as std::ffi::c_int as std::ffi::c_uint
        {
            if ((*attr).prefix).is_null()
                && xmlStrEqual(
                    (*attr).name,
                    b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
            {
                let mut ns_1: xmlNsPtr = 0 as *mut xmlNs;
                ns_1 = (*elem).nsDef as xmlNsPtr;
                while !ns_1.is_null() {
                    if ((*ns_1).prefix).is_null() {
                        if xmlStrEqual((*attr).defaultValue, (*ns_1).href) == 0 {
                            xmlErrValidNode(
                                ctxt,
                                elem,
                                XML_DTD_ELEM_DEFAULT_NAMESPACE,
                                b"Element %s namespace name for default namespace does not match the DTD\n\0"
                                    as *const u8 as *const std::ffi::c_char,
                                (*elem).name,
                                NULL as *const xmlChar,
                                NULL as *const xmlChar,
                            );
                            ret = 0 as std::ffi::c_int;
                        }
                        break;
                    } else {
                        ns_1 = (*ns_1).next as xmlNsPtr;
                    }
                }
            } else if xmlStrEqual(
                (*attr).prefix,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                let mut ns_2: xmlNsPtr = 0 as *mut xmlNs;
                ns_2 = (*elem).nsDef as xmlNsPtr;
                while !ns_2.is_null() {
                    if xmlStrEqual((*attr).name, (*ns_2).prefix) != 0 {
                        if xmlStrEqual((*attr).defaultValue, (*ns_2).href) == 0 {
                            xmlErrValidNode(
                                ctxt,
                                elem,
                                XML_DTD_ELEM_NAMESPACE,
                                b"Element %s namespace name for %s does not match the DTD\n\0"
                                    as *const u8
                                    as *const std::ffi::c_char,
                                (*elem).name,
                                (*ns_2).prefix,
                                NULL as *const xmlChar,
                            );
                            ret = 0 as std::ffi::c_int;
                        }
                        break;
                    } else {
                        ns_2 = (*ns_2).next as xmlNsPtr;
                    }
                }
            }
        }
        attr = (*attr).nexth as xmlAttributePtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6344:1"]
pub unsafe extern "C" fn xmlValidateRoot(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: std::ffi::c_int = 0;
    if doc.is_null() {
        return 0 as std::ffi::c_int;
    }
    root = xmlDocGetRootElement(doc as *const xmlDoc);
    if root.is_null() || ((*root).name).is_null() {
        xmlErrValid(
            ctxt,
            XML_DTD_NO_ROOT,
            b"no root element\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    if !((*doc).intSubset).is_null() && !((*(*doc).intSubset).name).is_null() {
        if xmlStrEqual((*(*doc).intSubset).name, (*root).name) == 0 {
            if !((*root).ns).is_null() && !((*(*root).ns).prefix).is_null() {
                let mut fn_0: [xmlChar; 50] = [0; 50];
                let mut fullname: *mut xmlChar = 0 as *mut xmlChar;
                fullname = xmlBuildQName(
                    (*root).name,
                    (*(*root).ns).prefix,
                    fn_0.as_mut_ptr(),
                    50 as std::ffi::c_int,
                );
                if fullname.is_null() {
                    xmlVErrMemory(ctxt, NULL as *const std::ffi::c_char);
                    return 0 as std::ffi::c_int;
                }
                ret = xmlStrEqual((*(*doc).intSubset).name, fullname);
                if fullname != fn_0.as_mut_ptr() && fullname != (*root).name as *mut xmlChar {
                    xmlFree.expect("non-null function pointer")(fullname as *mut std::ffi::c_void);
                }
                if ret == 1 as std::ffi::c_int {
                    current_block = 2472493081765704423;
                } else {
                    current_block = 17860125682698302841;
                }
            } else {
                current_block = 17860125682698302841;
            }
            match current_block {
                2472493081765704423 => {}
                _ => {
                    if !(xmlStrEqual(
                        (*(*doc).intSubset).name,
                        b"HTML\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                        && xmlStrEqual(
                            (*root).name,
                            b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0)
                    {
                        xmlErrValidNode(
                            ctxt,
                            root,
                            XML_DTD_ROOT_NAME,
                            b"root and DTD name do not match '%s' and '%s'\n\0" as *const u8
                                as *const std::ffi::c_char,
                            (*root).name,
                            (*(*doc).intSubset).name,
                            NULL as *const xmlChar,
                        );
                        return 0 as std::ffi::c_int;
                    }
                }
            }
        }
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "6408:1"]
pub unsafe extern "C" fn xmlValidateElement(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
) -> std::ffi::c_int {
    let mut child: xmlNodePtr = 0 as *mut xmlNode;
    let mut attr: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut value: *const xmlChar = 0 as *const xmlChar;
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    if elem.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*elem).type_0 as std::ffi::c_uint
        == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
        || (*elem).type_0 as std::ffi::c_uint
            == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
        || (*elem).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 1 as std::ffi::c_int;
    }
    if doc.is_null() {
        return 0 as std::ffi::c_int;
    } else if ((*doc).intSubset).is_null() && ((*doc).extSubset).is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*elem).type_0 as std::ffi::c_uint
        == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 1 as std::ffi::c_int;
    }
    ret &= xmlValidateOneElement(ctxt, doc, elem);
    if (*elem).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        attr = (*elem).properties as xmlAttrPtr;
        while !attr.is_null() {
            value = xmlNodeListGetString(doc, (*attr).children, 0 as std::ffi::c_int);
            ret &= xmlValidateOneAttribute(ctxt, doc, elem, attr, value);
            if !value.is_null() {
                xmlFree.expect("non-null function pointer")(
                    value as *mut std::ffi::c_char as *mut std::ffi::c_void,
                );
            }
            attr = (*attr).next as xmlAttrPtr;
        }
        ns = (*elem).nsDef as xmlNsPtr;
        while !ns.is_null() {
            if ((*elem).ns).is_null() {
                ret &= xmlValidateOneNamespace(
                    ctxt,
                    doc,
                    elem,
                    NULL as *const xmlChar,
                    ns,
                    (*ns).href,
                );
            } else {
                ret &=
                    xmlValidateOneNamespace(ctxt, doc, elem, (*(*elem).ns).prefix, ns, (*ns).href);
            }
            ns = (*ns).next as xmlNsPtr;
        }
    }
    child = (*elem).children as xmlNodePtr;
    while !child.is_null() {
        ret &= xmlValidateElement(ctxt, doc, child);
        child = (*child).next as xmlNodePtr;
    }
    return ret;
}
#[c2rust::src_loc = "6473:1"]
unsafe extern "C" fn xmlValidateRef(
    mut ref_0: xmlRefPtr,
    mut ctxt: xmlValidCtxtPtr,
    mut name: *const xmlChar,
) {
    let mut id: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut attr: xmlAttrPtr = 0 as *mut xmlAttr;
    if ref_0.is_null() {
        return;
    }
    if ((*ref_0).attr).is_null() && ((*ref_0).name).is_null() {
        return;
    }
    attr = (*ref_0).attr;
    if attr.is_null() {
        let mut dup: *mut xmlChar = 0 as *mut xmlChar;
        let mut str: *mut xmlChar = NULL as *mut xmlChar;
        let mut cur: *mut xmlChar = 0 as *mut xmlChar;
        let mut save: xmlChar = 0;
        dup = xmlStrdup(name);
        if dup.is_null() {
            (*ctxt).valid = 0 as std::ffi::c_int;
            return;
        }
        cur = dup;
        while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
            str = cur;
            while *cur as std::ffi::c_int != 0 as std::ffi::c_int
                && !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                cur = cur.offset(1);
            }
            save = *cur;
            *cur = 0 as xmlChar;
            id = xmlGetID((*ctxt).doc, str);
            if id.is_null() {
                xmlErrValidNodeNr(
                    ctxt,
                    NULL as xmlNodePtr,
                    XML_DTD_UNKNOWN_ID,
                    b"attribute %s line %d references an unknown ID \"%s\"\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*ref_0).name,
                    (*ref_0).lineno,
                    str,
                );
                (*ctxt).valid = 0 as std::ffi::c_int;
            }
            if save as std::ffi::c_int == 0 as std::ffi::c_int {
                break;
            }
            *cur = save;
            while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                cur = cur.offset(1);
            }
        }
        xmlFree.expect("non-null function pointer")(dup as *mut std::ffi::c_void);
    } else if (*attr).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_IDREF as std::ffi::c_int as std::ffi::c_uint
    {
        id = xmlGetID((*ctxt).doc, name);
        if id.is_null() {
            xmlErrValidNode(
                ctxt,
                (*attr).parent as xmlNodePtr,
                XML_DTD_UNKNOWN_ID,
                b"IDREF attribute %s references an unknown ID \"%s\"\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*attr).name,
                name,
                NULL as *const xmlChar,
            );
            (*ctxt).valid = 0 as std::ffi::c_int;
        }
    } else if (*attr).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_IDREFS as std::ffi::c_int as std::ffi::c_uint
    {
        let mut dup_0: *mut xmlChar = 0 as *mut xmlChar;
        let mut str_0: *mut xmlChar = NULL as *mut xmlChar;
        let mut cur_0: *mut xmlChar = 0 as *mut xmlChar;
        let mut save_0: xmlChar = 0;
        dup_0 = xmlStrdup(name);
        if dup_0.is_null() {
            xmlVErrMemory(
                ctxt,
                b"IDREFS split\0" as *const u8 as *const std::ffi::c_char,
            );
            (*ctxt).valid = 0 as std::ffi::c_int;
            return;
        }
        cur_0 = dup_0;
        while *cur_0 as std::ffi::c_int != 0 as std::ffi::c_int {
            str_0 = cur_0;
            while *cur_0 as std::ffi::c_int != 0 as std::ffi::c_int
                && !(*cur_0 as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur_0 as std::ffi::c_int
                        && *cur_0 as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur_0 as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                cur_0 = cur_0.offset(1);
            }
            save_0 = *cur_0;
            *cur_0 = 0 as xmlChar;
            id = xmlGetID((*ctxt).doc, str_0);
            if id.is_null() {
                xmlErrValidNode(
                    ctxt,
                    (*attr).parent as xmlNodePtr,
                    XML_DTD_UNKNOWN_ID,
                    b"IDREFS attribute %s references an unknown ID \"%s\"\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*attr).name,
                    str_0,
                    NULL as *const xmlChar,
                );
                (*ctxt).valid = 0 as std::ffi::c_int;
            }
            if save_0 as std::ffi::c_int == 0 as std::ffi::c_int {
                break;
            }
            *cur_0 = save_0;
            while *cur_0 as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur_0 as std::ffi::c_int
                    && *cur_0 as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur_0 as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                cur_0 = cur_0.offset(1);
            }
        }
        xmlFree.expect("non-null function pointer")(dup_0 as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "6557:1"]
unsafe extern "C" fn xmlWalkValidateList(
    mut data: *const std::ffi::c_void,
    mut user: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut memo: xmlValidateMemoPtr = user as xmlValidateMemoPtr;
    xmlValidateRef(data as xmlRefPtr, (*memo).ctxt, (*memo).name);
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "6572:1"]
unsafe extern "C" fn xmlValidateCheckRefCallback(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut ref_list: xmlListPtr = payload as xmlListPtr;
    let mut ctxt: xmlValidCtxtPtr = data as xmlValidCtxtPtr;
    let mut memo: xmlValidateMemo = xmlValidateMemo_t {
        ctxt: 0 as *mut xmlValidCtxt,
        name: 0 as *const xmlChar,
    };
    if ref_list.is_null() {
        return;
    }
    memo.ctxt = ctxt;
    memo.name = name;
    xmlListWalk(
        ref_list,
        Some(
            xmlWalkValidateList
                as unsafe extern "C" fn(
                    *const std::ffi::c_void,
                    *mut std::ffi::c_void,
                ) -> std::ffi::c_int,
        ),
        &mut memo as *mut xmlValidateMemo as *mut std::ffi::c_void,
    );
}
#[no_mangle]
#[c2rust::src_loc = "6602:1"]
pub unsafe extern "C" fn xmlValidateDocumentFinal(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
) -> std::ffi::c_int {
    let mut table: xmlRefTablePtr = 0 as *mut xmlRefTable;
    let mut save: std::ffi::c_uint = 0;
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if doc.is_null() {
        xmlErrValid(
            ctxt,
            XML_DTD_NO_DOC,
            b"xmlValidateDocumentFinal: doc == NULL\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    save = (*ctxt).finishDtd;
    (*ctxt).finishDtd = 0 as std::ffi::c_uint;
    table = (*doc).refs as xmlRefTablePtr;
    (*ctxt).doc = doc;
    (*ctxt).valid = 1 as std::ffi::c_int;
    xmlHashScan(
        table as xmlHashTablePtr,
        Some(
            xmlValidateCheckRefCallback
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                ) -> (),
        ),
        ctxt as *mut std::ffi::c_void,
    );
    (*ctxt).finishDtd = save;
    return (*ctxt).valid;
}
#[no_mangle]
#[c2rust::src_loc = "6653:1"]
pub unsafe extern "C" fn xmlValidateDtd(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut dtd: xmlDtdPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut oldExt: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut oldInt: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    if dtd.is_null() {
        return 0 as std::ffi::c_int;
    }
    if doc.is_null() {
        return 0 as std::ffi::c_int;
    }
    oldExt = (*doc).extSubset as xmlDtdPtr;
    oldInt = (*doc).intSubset as xmlDtdPtr;
    (*doc).extSubset = dtd as *mut _xmlDtd;
    (*doc).intSubset = NULL as *mut _xmlDtd;
    ret = xmlValidateRoot(ctxt, doc);
    if ret == 0 as std::ffi::c_int {
        (*doc).extSubset = oldExt as *mut _xmlDtd;
        (*doc).intSubset = oldInt as *mut _xmlDtd;
        return ret;
    }
    if !((*doc).ids).is_null() {
        xmlFreeIDTable((*doc).ids as xmlIDTablePtr);
        (*doc).ids = NULL as *mut std::ffi::c_void;
    }
    if !((*doc).refs).is_null() {
        xmlFreeRefTable((*doc).refs as xmlRefTablePtr);
        (*doc).refs = NULL as *mut std::ffi::c_void;
    }
    root = xmlDocGetRootElement(doc as *const xmlDoc);
    ret = xmlValidateElement(ctxt, doc, root);
    ret &= xmlValidateDocumentFinal(ctxt, doc);
    (*doc).extSubset = oldExt as *mut _xmlDtd;
    (*doc).intSubset = oldInt as *mut _xmlDtd;
    return ret;
}
#[c2rust::src_loc = "6687:1"]
unsafe extern "C" fn xmlValidateNotationCallback(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut cur: xmlEntityPtr = payload as xmlEntityPtr;
    let mut ctxt: xmlValidCtxtPtr = data as xmlValidCtxtPtr;
    if cur.is_null() {
        return;
    }
    if (*cur).etype as std::ffi::c_uint
        == XML_EXTERNAL_GENERAL_UNPARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
    {
        let mut notation: *mut xmlChar = (*cur).content;
        if !notation.is_null() {
            let mut ret: std::ffi::c_int = 0;
            ret = xmlValidateNotationUse(ctxt, (*cur).doc as xmlDocPtr, notation);
            if ret != 1 as std::ffi::c_int {
                (*ctxt).valid = 0 as std::ffi::c_int;
            }
        }
    }
}
#[c2rust::src_loc = "6708:1"]
unsafe extern "C" fn xmlValidateAttributeCallback(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut cur: xmlAttributePtr = payload as xmlAttributePtr;
    let mut ctxt: xmlValidCtxtPtr = data as xmlValidCtxtPtr;
    let mut ret: std::ffi::c_int = 0;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut elem: xmlElementPtr = NULL as xmlElementPtr;
    if cur.is_null() {
        return;
    }
    match (*cur).atype as std::ffi::c_uint {
        5 | 6 | 10 => {
            if !((*cur).defaultValue).is_null() {
                ret = xmlValidateAttributeValue2(
                    ctxt,
                    (*ctxt).doc,
                    (*cur).name,
                    (*cur).atype,
                    (*cur).defaultValue,
                );
                if ret == 0 as std::ffi::c_int && (*ctxt).valid == 1 as std::ffi::c_int {
                    (*ctxt).valid = 0 as std::ffi::c_int;
                }
            }
            if !((*cur).tree).is_null() {
                let mut tree: xmlEnumerationPtr = (*cur).tree;
                while !tree.is_null() {
                    ret = xmlValidateAttributeValue2(
                        ctxt,
                        (*ctxt).doc,
                        (*cur).name,
                        (*cur).atype,
                        (*tree).name,
                    );
                    if ret == 0 as std::ffi::c_int && (*ctxt).valid == 1 as std::ffi::c_int {
                        (*ctxt).valid = 0 as std::ffi::c_int;
                    }
                    tree = (*tree).next as xmlEnumerationPtr;
                }
            }
        }
        1 | 2 | 3 | 4 | 7 | 8 | 9 | _ => {}
    }
    if (*cur).atype as std::ffi::c_uint
        == XML_ATTRIBUTE_NOTATION as std::ffi::c_int as std::ffi::c_uint
    {
        doc = (*cur).doc as xmlDocPtr;
        if ((*cur).elem).is_null() {
            xmlErrValid(
                ctxt,
                XML_ERR_INTERNAL_ERROR,
                b"xmlValidateAttributeCallback(%s): internal error\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*cur).name as *const std::ffi::c_char,
            );
            return;
        }
        if !doc.is_null() {
            elem = xmlGetDtdElementDesc((*doc).intSubset as xmlDtdPtr, (*cur).elem);
        }
        if elem.is_null() && !doc.is_null() {
            elem = xmlGetDtdElementDesc((*doc).extSubset as xmlDtdPtr, (*cur).elem);
        }
        if elem.is_null()
            && !((*cur).parent).is_null()
            && (*(*cur).parent).type_0 as std::ffi::c_uint
                == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            elem = xmlGetDtdElementDesc((*cur).parent as xmlDtdPtr, (*cur).elem);
        }
        if elem.is_null() {
            xmlErrValidNode(
                ctxt,
                NULL as xmlNodePtr,
                XML_DTD_UNKNOWN_ELEM,
                b"attribute %s: could not find decl for element %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*cur).name,
                (*cur).elem,
                NULL as *const xmlChar,
            );
            return;
        }
        if (*elem).etype as std::ffi::c_uint
            == XML_ELEMENT_TYPE_EMPTY as std::ffi::c_int as std::ffi::c_uint
        {
            xmlErrValidNode(
                ctxt,
                NULL as xmlNodePtr,
                XML_DTD_EMPTY_NOTATION,
                b"NOTATION attribute %s declared for EMPTY element %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*cur).name,
                (*cur).elem,
                NULL as *const xmlChar,
            );
            (*ctxt).valid = 0 as std::ffi::c_int;
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "6797:1"]
pub unsafe extern "C" fn xmlValidateDtdFinal(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
) -> std::ffi::c_int {
    let mut dtd: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut table: xmlAttributeTablePtr = 0 as *mut xmlAttributeTable;
    let mut entities: xmlEntitiesTablePtr = 0 as *mut xmlEntitiesTable;
    if doc.is_null() || ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if ((*doc).intSubset).is_null() && ((*doc).extSubset).is_null() {
        return 0 as std::ffi::c_int;
    }
    (*ctxt).doc = doc;
    (*ctxt).valid = 1 as std::ffi::c_int;
    dtd = (*doc).intSubset as xmlDtdPtr;
    if !dtd.is_null() && !((*dtd).attributes).is_null() {
        table = (*dtd).attributes as xmlAttributeTablePtr;
        xmlHashScan(
            table as xmlHashTablePtr,
            Some(
                xmlValidateAttributeCallback
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            ctxt as *mut std::ffi::c_void,
        );
    }
    if !dtd.is_null() && !((*dtd).entities).is_null() {
        entities = (*dtd).entities as xmlEntitiesTablePtr;
        xmlHashScan(
            entities as xmlHashTablePtr,
            Some(
                xmlValidateNotationCallback
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            ctxt as *mut std::ffi::c_void,
        );
    }
    dtd = (*doc).extSubset as xmlDtdPtr;
    if !dtd.is_null() && !((*dtd).attributes).is_null() {
        table = (*dtd).attributes as xmlAttributeTablePtr;
        xmlHashScan(
            table as xmlHashTablePtr,
            Some(
                xmlValidateAttributeCallback
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            ctxt as *mut std::ffi::c_void,
        );
    }
    if !dtd.is_null() && !((*dtd).entities).is_null() {
        entities = (*dtd).entities as xmlEntitiesTablePtr;
        xmlHashScan(
            entities as xmlHashTablePtr,
            Some(
                xmlValidateNotationCallback
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            ctxt as *mut std::ffi::c_void,
        );
    }
    return (*ctxt).valid;
}
#[no_mangle]
#[c2rust::src_loc = "6843:1"]
pub unsafe extern "C" fn xmlValidateDocument(
    mut ctxt: xmlValidCtxtPtr,
    mut doc: xmlDocPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    if doc.is_null() {
        return 0 as std::ffi::c_int;
    }
    if ((*doc).intSubset).is_null() && ((*doc).extSubset).is_null() {
        xmlErrValid(
            ctxt,
            XML_DTD_NO_DTD,
            b"no DTD found!\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    if !((*doc).intSubset).is_null()
        && (!((*(*doc).intSubset).SystemID).is_null()
            || !((*(*doc).intSubset).ExternalID).is_null())
        && ((*doc).extSubset).is_null()
    {
        let mut sysID: *mut xmlChar = 0 as *mut xmlChar;
        if !((*(*doc).intSubset).SystemID).is_null() {
            sysID = xmlBuildURI((*(*doc).intSubset).SystemID, (*doc).URL);
            if sysID.is_null() {
                xmlErrValid(
                    ctxt,
                    XML_DTD_LOAD_ERROR,
                    b"Could not build URI for external subset \"%s\"\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*(*doc).intSubset).SystemID as *const std::ffi::c_char,
                );
                return 0 as std::ffi::c_int;
            }
        } else {
            sysID = NULL as *mut xmlChar;
        }
        (*doc).extSubset =
            xmlParseDTD((*(*doc).intSubset).ExternalID, sysID as *const xmlChar) as *mut _xmlDtd;
        if !sysID.is_null() {
            xmlFree.expect("non-null function pointer")(sysID as *mut std::ffi::c_void);
        }
        if ((*doc).extSubset).is_null() {
            if !((*(*doc).intSubset).SystemID).is_null() {
                xmlErrValid(
                    ctxt,
                    XML_DTD_LOAD_ERROR,
                    b"Could not load the external subset \"%s\"\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*(*doc).intSubset).SystemID as *const std::ffi::c_char,
                );
            } else {
                xmlErrValid(
                    ctxt,
                    XML_DTD_LOAD_ERROR,
                    b"Could not load the external subset \"%s\"\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*(*doc).intSubset).ExternalID as *const std::ffi::c_char,
                );
            }
            return 0 as std::ffi::c_int;
        }
    }
    if !((*doc).ids).is_null() {
        xmlFreeIDTable((*doc).ids as xmlIDTablePtr);
        (*doc).ids = NULL as *mut std::ffi::c_void;
    }
    if !((*doc).refs).is_null() {
        xmlFreeRefTable((*doc).refs as xmlRefTablePtr);
        (*doc).refs = NULL as *mut std::ffi::c_void;
    }
    ret = xmlValidateDtdFinal(ctxt, doc);
    if xmlValidateRoot(ctxt, doc) == 0 {
        return 0 as std::ffi::c_int;
    }
    root = xmlDocGetRootElement(doc as *const xmlDoc);
    ret &= xmlValidateElement(ctxt, doc, root);
    ret &= xmlValidateDocumentFinal(ctxt, doc);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6922:1"]
pub unsafe extern "C" fn xmlValidGetPotentialChildren(
    mut ctree: *mut xmlElementContent,
    mut names: *mut *const xmlChar,
    mut len: *mut std::ffi::c_int,
    mut max: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    if ctree.is_null() || names.is_null() || len.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if *len >= max {
        return *len;
    }
    match (*ctree).type_0 as std::ffi::c_uint {
        1 => {
            i = 0 as std::ffi::c_int;
            while i < *len {
                if xmlStrEqual(
                    b"#PCDATA\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    *names.offset(i as isize),
                ) != 0
                {
                    return *len;
                }
                i += 1;
            }
            let fresh17 = *len;
            *len = *len + 1;
            let ref mut fresh18 = *names.offset(fresh17 as isize);
            *fresh18 = b"#PCDATA\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
        }
        2 => {
            i = 0 as std::ffi::c_int;
            while i < *len {
                if xmlStrEqual((*ctree).name, *names.offset(i as isize)) != 0 {
                    return *len;
                }
                i += 1;
            }
            let fresh19 = *len;
            *len = *len + 1;
            let ref mut fresh20 = *names.offset(fresh19 as isize);
            *fresh20 = (*ctree).name;
        }
        3 => {
            xmlValidGetPotentialChildren((*ctree).c1 as *mut xmlElementContent, names, len, max);
            xmlValidGetPotentialChildren((*ctree).c2 as *mut xmlElementContent, names, len, max);
        }
        4 => {
            xmlValidGetPotentialChildren((*ctree).c1 as *mut xmlElementContent, names, len, max);
            xmlValidGetPotentialChildren((*ctree).c2 as *mut xmlElementContent, names, len, max);
        }
        _ => {}
    }
    return *len;
}
#[c2rust::src_loc = "6959:1"]
unsafe extern "C" fn xmlNoValidityErr(
    mut ctx: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
}
#[no_mangle]
#[c2rust::src_loc = "6989:1"]
pub unsafe extern "C" fn xmlValidGetValidElements(
    mut prev: *mut xmlNode,
    mut next: *mut xmlNode,
    mut names: *mut *const xmlChar,
    mut max: std::ffi::c_int,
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
    let mut nb_valid_elements: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut elements: [*const xmlChar; 256] = [
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
        0 as *const xmlChar,
    ];
    let mut nb_elements: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut ref_node: *mut xmlNode = 0 as *mut xmlNode;
    let mut parent: *mut xmlNode = 0 as *mut xmlNode;
    let mut test_node: *mut xmlNode = 0 as *mut xmlNode;
    let mut prev_next: *mut xmlNode = 0 as *mut xmlNode;
    let mut next_prev: *mut xmlNode = 0 as *mut xmlNode;
    let mut parent_childs: *mut xmlNode = 0 as *mut xmlNode;
    let mut parent_last: *mut xmlNode = 0 as *mut xmlNode;
    let mut element_desc: *mut xmlElement = 0 as *mut xmlElement;
    if prev.is_null() && next.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if names.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if max <= 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    memset(
        &mut vctxt as *mut xmlValidCtxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlValidCtxt>() as size_t,
    );
    vctxt.error = Some(
        xmlNoValidityErr
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as xmlValidityErrorFunc;
    nb_valid_elements = 0 as std::ffi::c_int;
    ref_node = if !prev.is_null() { prev } else { next };
    parent = (*ref_node).parent as *mut xmlNode;
    element_desc = xmlGetDtdElementDesc((*(*parent).doc).intSubset as xmlDtdPtr, (*parent).name)
        as *mut xmlElement;
    if element_desc.is_null() && !((*(*parent).doc).extSubset).is_null() {
        element_desc = xmlGetDtdElementDesc((*(*parent).doc).extSubset as xmlDtdPtr, (*parent).name)
            as *mut xmlElement;
    }
    if element_desc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    prev_next = (if !prev.is_null() {
        (*prev).next
    } else {
        NULL as *mut _xmlNode
    }) as *mut xmlNode;
    next_prev = (if !next.is_null() {
        (*next).prev
    } else {
        NULL as *mut _xmlNode
    }) as *mut xmlNode;
    parent_childs = (*parent).children as *mut xmlNode;
    parent_last = (*parent).last as *mut xmlNode;
    test_node = xmlNewDocNode(
        (*ref_node).doc as xmlDocPtr,
        NULL as xmlNsPtr,
        b"<!dummy?>\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        NULL as *const xmlChar,
    ) as *mut xmlNode;
    if test_node.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*test_node).parent = parent as *mut _xmlNode;
    (*test_node).prev = prev as *mut _xmlNode;
    (*test_node).next = next as *mut _xmlNode;
    name = (*test_node).name;
    if !prev.is_null() {
        (*prev).next = test_node as *mut _xmlNode;
    } else {
        (*parent).children = test_node as *mut _xmlNode;
    }
    if !next.is_null() {
        (*next).prev = test_node as *mut _xmlNode;
    } else {
        (*parent).last = test_node as *mut _xmlNode;
    }
    nb_elements = xmlValidGetPotentialChildren(
        (*element_desc).content as *mut xmlElementContent,
        elements.as_mut_ptr(),
        &mut nb_elements,
        256 as std::ffi::c_int,
    );
    i = 0 as std::ffi::c_int;
    while i < nb_elements {
        (*test_node).name = elements[i as usize];
        if xmlValidateOneElement(&mut vctxt, (*parent).doc as xmlDocPtr, parent as xmlNodePtr) != 0
        {
            let mut j: std::ffi::c_int = 0;
            j = 0 as std::ffi::c_int;
            while j < nb_valid_elements {
                if xmlStrEqual(elements[i as usize], *names.offset(j as isize)) != 0 {
                    break;
                }
                j += 1;
            }
            let fresh21 = nb_valid_elements;
            nb_valid_elements = nb_valid_elements + 1;
            let ref mut fresh22 = *names.offset(fresh21 as isize);
            *fresh22 = elements[i as usize];
            if nb_valid_elements >= max {
                break;
            }
        }
        i += 1;
    }
    if !prev.is_null() {
        (*prev).next = prev_next as *mut _xmlNode;
    }
    if !next.is_null() {
        (*next).prev = next_prev as *mut _xmlNode;
    }
    (*parent).children = parent_childs as *mut _xmlNode;
    (*parent).last = parent_last as *mut _xmlNode;
    (*test_node).name = name;
    xmlFreeNode(test_node as xmlNodePtr);
    return nb_valid_elements;
}
